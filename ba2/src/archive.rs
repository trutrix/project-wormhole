use std::path::PathBuf;

use serde::ser::SerializeStruct;

use crate::header::{BA2Header, BASE_HEADER_SIZE};

use super::dev::*;



fn invalid_data(message: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message)
}

/// Read one block of data, and decompress it if it is packed
fn read_block(file: &mut File, offset: u64, packed_size: u32, unpacked_size: u32, lz4: bool) -> Result<Vec<u8>, std::io::Error> {
    let stored_size = if packed_size > 0 { packed_size } else { unpacked_size };
    let mut raw = vec![0u8; stored_size as usize];
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(&mut raw)?;

    if packed_size == 0 {
        Ok(raw)
    } else if lz4 {
        lz4_flex::block::decompress(&raw, unpacked_size as usize).map_err(|e| invalid_data(&e.to_string()))
    } else {
        let mut data = vec![0u8; unpacked_size as usize];
        flate2::read::ZlibDecoder::new(raw.as_slice()).read_exact(&mut data)?;
        Ok(data)
    }
}

pub struct BA2Archive {
    pub header: BA2Header,
    pub files: BTreeMap<String, BA2Entry>,
    file_handle: File
}

impl BA2Archive {
    pub fn open(path: &str) -> Result<Self, std::io::Error> {

        // Open file
        let mut file_handle = File::open(path)?;

        // Read header
        let mut header_buf = vec![0u8; BASE_HEADER_SIZE];
        file_handle.read_exact(&mut header_buf)?;

        // Some versions have a longer header
        let version = u32::from_le_bytes(header_buf[4..8].try_into().unwrap());
        header_buf.resize(BA2Header::size_for_version(version), 0);
        file_handle.read_exact(&mut header_buf[BASE_HEADER_SIZE..])?;

        // Parse header
        let (_, header) = BA2Header::parse(&header_buf).map_err(|_| invalid_data("Not a BA2 archive"))?;

        // Initialize file map
        let mut files = BTreeMap::new();

        // Read name table
        let mut names = get_file_names(&mut file_handle, header.name_table_offset)?;

        // Seek to start of file entries
        file_handle.seek(SeekFrom::Start(header.size() as u64))?;

        // Change behavior based on archive type
        if header.is_general_archive() {

            // General archives have a name table and a list of file entries, no nested structure
            // Create buffer for file entries (36 bytes each)
            let mut buf = vec![0u8; header.file_count as usize * 36];

            // Read file entries into buffer
            file_handle.read_exact(&mut buf)?;

            // Parse general file entries
            let (_, mut items) = many0(complete(GeneralEntry::parse))(&buf).unwrap();
            
            // Check if name table and entry count match
            if names.len() != items.len() {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Name table and entry count mismatch"));
            }

            // Create file map from names and entries
            for _i in 0..names.len() {
                files.insert(normalize_esm_path(names.pop().unwrap().as_str()), items.pop().unwrap().into());
            }

            } else if header.is_texture_archive() {

            // Texture archives have a name table and a list of texture entries, each with a list of chunks, allocating the correct memory beforehand is not possible
            

            // Create buffer for texture entries (24 bytes each)
            let mut buf = [0u8; 24];
            let mut entries = Vec::new();

            // Read texture entries into buffer
            for _i in 0..header.file_count {

                // Read texture entry
                file_handle.read_exact(&mut buf)?;

                // Parse texture entry
                let (_, entry) = TextureEntry::parse(&buf).unwrap();

                // Create buffer for chunks
                let mut chunk_buf = vec![0u8; entry.num_chunks as usize * entry.chunk_header_size as usize];

                // Read chunks into buffer
                file_handle.read_exact(&mut chunk_buf)?;
                
                // Parse chunks
                let (_, chunks) = count(TextureChunk::parse, entry.num_chunks as usize)(chunk_buf.as_slice())
                    .map_err(|_| invalid_data("Invalid texture chunks"))?;

                // Store entry and chunks
                entries.push((entry, chunks));

            }

            if names.len() != entries.len() {
                return Err(invalid_data("Name table and entry count mismatch"));
            }

            for (name, (texture, chunks)) in names.iter().zip(entries) {
                // The first chunk has the largest mip level
                let Some(first) = chunks.first().copied() else {
                    return Err(invalid_data("Texture without chunks"));
                };

                files.insert(normalize_esm_path(name), BA2Entry {
                    packed_size: first.packed_size,
                    unpacked_size: first.unpacked_size,
                    offset: first.offset,
                    texture: Some(texture),
                    chunks
                });
            }
        } else {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Unknown archive type"));
        }

        Ok(BA2Archive { header, files, file_handle })

    }

    pub fn read_file(&mut self, name: &str) -> Result<Vec<u8>, std::io::Error> {
        // Standardize path
        let name = normalize_esm_path(name);

        // Get file entry
        let entry = self.files.get(name.as_str()).ok_or(std::io::Error::new(std::io::ErrorKind::NotFound, "File not found"))?;
        
        let lz4 = self.header.uses_lz4();

        let real_buf = if entry.chunks.is_empty() {
            read_block(&mut self.file_handle, entry.offset, entry.packed_size, entry.unpacked_size, lz4)?
        } else {
            // The mip levels of a texture are spread over its chunks, from large to small
            let mut data = Vec::new();
            for chunk in &entry.chunks {
                data.extend(read_block(&mut self.file_handle, chunk.offset, chunk.packed_size, chunk.unpacked_size, lz4)?);
            }
            data
        };

        if self.header.is_texture_archive() && name.ends_with(".dds") {

            let td = entry.texture.as_ref().unwrap();

            let mut dds = image_dds::ddsfile::Dds::new_dxgi(image_dds::ddsfile::NewDxgiParams {
                height: td.texture_height as u32,
                width: td.texture_width as u32,
                depth: None,
                format: image_dds::ddsfile::DxgiFormat::try_from(td.format).map_err(|_| invalid_data("Unknown texture format"))?,
                mipmap_levels: Some(td.mip_levels.max(1) as u32),
                array_layers: None,
                caps2: None,
                is_cubemap: td.is_cubemap == 1,
                resource_dimension: image_dds::ddsfile::D3D10ResourceDimension::Texture2D,
                alpha_mode: image_dds::ddsfile::AlphaMode::Opaque,
            }).map_err(|e| invalid_data(&e.to_string()))?;

            dds.data = real_buf;
            let mut dds_raw = Vec::new();
            dds.write(&mut dds_raw).map_err(|e| invalid_data(&e.to_string()))?;

            Ok(dds_raw)

        } else {
            Ok(real_buf)
        }

    }

    #[cfg(debug_assertions)]
    pub fn read_all_files(&mut self) -> Vec<(String, Vec<u8>)> {
        let mut out_files: Vec<(String, Vec<u8>)> = Vec::new();

        let file_copy = self.files.clone();
        let keys: Vec<&String> = file_copy.keys().collect();

        for name in keys {
            let data = self.read_file(name).unwrap();
            out_files.push((name.clone(), data));
        }

        out_files
    }
}

impl std::fmt::Debug for BA2Archive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BA2 Archive\nType: {:?}\nFiles: {}", self.header.archive_type, self.files.len())
    }
}




#[derive(Debug, Clone)]
pub struct BA2Entry {
    pub packed_size: u32,
    pub unpacked_size: u32,
    pub offset: u64,
    pub texture: Option<TextureEntry>,
    /// Every chunk of a texture. Empty for general archives.
    pub chunks: Vec<TextureChunk>
}


#[derive(Debug, NomLE, Clone)]
pub struct GeneralEntry {
    pub unknown0: u32,
    pub ext: [u8;4],
    pub unknown1: u32,
    pub unknown2: u32,
    pub offset: u64,
    pub packed_size: u32,
    pub unpacked_size: u32,
    pub unknown3: u32
}


impl From<GeneralEntry> for BA2Entry {
    fn from(value: GeneralEntry) -> Self {
        BA2Entry {
            packed_size: value.packed_size,
            unpacked_size: value.unpacked_size,
            offset: value.offset,
            texture: None,
            chunks: Vec::new()
        }
    }
}


#[derive(Debug, NomLE, Clone)]
pub struct TextureEntry {
    pub filename_hash: u32,
    pub file_extension: u32,
    pub directory_hash: u32,
    pub unknown: u8,
    pub num_chunks: u8,
    pub chunk_header_size: u16,
    pub texture_height: u16,
    pub texture_width: u16,
    pub mip_levels: u8,
    pub format: u8,
    pub is_cubemap: u8,
    pub tile_mode: u8
}

#[derive(Debug, NomLE, Clone, Copy)]
pub struct TextureChunk {
    pub offset: u64,
    pub packed_size: u32,
    pub unpacked_size: u32,
    pub start_mip: u16,
    pub end_mip: u16,
    pub align: u32
}

#[derive(Debug, NomLE)]
pub struct TextureData {
    pub chunk: TextureChunk,
    pub data: Vec<u8>
}



pub struct BA2ArchiveGroup {
    pub archives: Vec<BA2Archive>
}

impl BA2ArchiveGroup {

    pub fn open_all(dir: PathBuf) -> Result<Self, String> {
        let mut archives = Vec::new();

        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let path_str = path.to_str().unwrap();

            if path_str.ends_with(".ba2") {
                match BA2Archive::open(path_str) {
                    Ok(archive) => archives.push(archive),
                    Err(e) => return Err(format!("Error opening archive: {}", e))
                }
            }
        }

        Ok(BA2ArchiveGroup { archives })
    }

    pub fn read_file(&mut self, name: &str) -> Result<Vec<u8>, std::io::Error> {
        for archive in self.archives.iter_mut() {
            if let Ok(data) = archive.read_file(name) {
                return Ok(data);
            }
        }

        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "File not found"))
    }

}


// ================================================================================

pub struct BA2Archive2 {
    pub header: BA2Header

}

impl Parse<&[u8]> for BA2Archive2 {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, error::Error<&[u8]>> {
        let (i, header) = BA2Header::parse(i)?;

        Ok((i, BA2Archive2 { header }))
    }
}

impl serde::Serialize for BA2Archive2 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("BA2Archive2", 1)?;
        state.serialize_field("header", &self.header)?;
        state.end()
    }
}