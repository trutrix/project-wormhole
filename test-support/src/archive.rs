//! Builds Fallout 4 BA2 archives.

const HEADER_SIZE: usize = 24;
const GENERAL_ENTRY_SIZE: usize = 36;
const TEXTURE_ENTRY_SIZE: usize = 24;
const TEXTURE_CHUNK_SIZE: usize = 24;

fn header(version: u32, kind: &[u8; 4], file_count: usize, name_table: usize) -> Vec<u8> {
    [
        &b"BTDX"[..],
        &version.to_le_bytes(),
        kind,
        &(file_count as u32).to_le_bytes(),
        &(name_table as u64).to_le_bytes(),
    ]
    .concat()
}

fn name(name: &str) -> Vec<u8> {
    [&(name.len() as u16).to_le_bytes()[..], name.as_bytes()].concat()
}

/// A `GNRL` archive. Each file is `(name, data, compress)`.
pub fn general(version: u32, files: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let data_start = HEADER_SIZE + files.len() * GENERAL_ENTRY_SIZE;
    let (mut entries, mut data, mut names) = (Vec::new(), Vec::new(), Vec::new());

    for (file_name, contents, compress) in files {
        let stored = if *compress { crate::zlib(contents) } else { contents.to_vec() };
        // A packed size of zero means the file is not compressed.
        let packed_size = if *compress { stored.len() as u32 } else { 0 };

        entries.extend([0; 16]); // hashes, extension and flags
        entries.extend(((data_start + data.len()) as u64).to_le_bytes());
        entries.extend(packed_size.to_le_bytes());
        entries.extend((contents.len() as u32).to_le_bytes());
        entries.extend(0xBAAD_F00Du32.to_le_bytes());

        data.extend(stored);
        names.extend(name(file_name));
    }

    let head = header(version, b"GNRL", files.len(), data_start + data.len());
    [head, entries, data, names].concat()
}

/// A `DX10` archive holding one compressed texture with a single mip level.
pub fn texture(file_name: &str, width: u16, height: u16, dxgi_format: u8, pixels: &[u8]) -> Vec<u8> {
    let data_start = HEADER_SIZE + TEXTURE_ENTRY_SIZE + TEXTURE_CHUNK_SIZE;
    let stored = crate::zlib(pixels);

    let mut entry = vec![0; 13]; // hashes, extension and an unknown byte
    entry.push(1); // chunk count
    entry.extend((TEXTURE_CHUNK_SIZE as u16).to_le_bytes());
    entry.extend(height.to_le_bytes());
    entry.extend(width.to_le_bytes());
    entry.extend([1, dxgi_format, 0, 8]); // mip levels, format, cubemap, tile mode

    let mut chunk = (data_start as u64).to_le_bytes().to_vec();
    chunk.extend((stored.len() as u32).to_le_bytes());
    chunk.extend((pixels.len() as u32).to_le_bytes());
    chunk.extend([0; 4]); // first and last mip
    chunk.extend(0xBAAD_F00Du32.to_le_bytes());

    let head = header(1, b"DX10", 1, data_start + stored.len());
    [head, entry, chunk, stored, name(file_name)].concat()
}
