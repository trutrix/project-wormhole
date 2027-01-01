use crate::dev::*;

use project_wormhole_shared::structs::fourcc::FourCC;
use nom::error::ErrorKind;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BA2Header {
    pub id: FourCC,
    pub version: u32,
    pub archive_type: FourCC,
    pub file_count: u32,
    pub name_table_offset: u64,
    /// Only stored in version 3 archives (Starfield)
    #[serde(default)]
    pub compression: u32
}

/// The part of the header that every version has
pub const BASE_HEADER_SIZE: usize = 24;

impl Parse<&[u8]> for BA2Header {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, error::Error<&[u8]>> {
        
        let (i, id) = FourCC::parse(i)?;

        if id.0 != *b"BTDX" {
            return Err(nom::Err::Error(error::Error::new(i, ErrorKind::Tag)));
        }

        let (i, version) = le_u32(i)?;

        let ab = i;
        let (i, archive_type) = FourCC::parse(i)?;


        if archive_type.0 != *b"GNRL" && archive_type.0 != *b"DX10" {
            return Err(nom::Err::Error(error::Error::new(&ab[0..4], ErrorKind::Tag)));
        }

        let (i, file_count) = le_u32(i)?;
        let (i, name_table_offset) = le_u64(i)?;

        // Starfield archives have a u64 with an unknown purpose, and version 3 a compression method.
        // Versions 7 and 8 belong to the Fallout 4 next-gen update and have the version 1 layout.
        let (i, _) = take(if matches!(version, 2 | 3) { 8usize } else { 0 })(i)?;
        let (i, compression) = if version == 3 { le_u32(i)? } else { (i, 0) };

        Ok((i, BA2Header { id, version, archive_type, file_count, name_table_offset, compression }))
    }
}


impl BA2Header {
    /// Where the file entries start
    pub fn size(&self) -> usize {
        Self::size_for_version(self.version)
    }

    pub fn size_for_version(version: u32) -> usize {
        match version {
            2 => BASE_HEADER_SIZE + 8,
            3 => BASE_HEADER_SIZE + 12,
            _ => BASE_HEADER_SIZE
        }
    }

    /// Everything else is zlib
    pub fn uses_lz4(&self) -> bool {
        self.compression == 3
    }

    pub fn is_texture_archive(&self) -> bool {
        self.archive_type.0 == *b"DX10"
    }

    pub fn is_general_archive(&self) -> bool {
        self.archive_type.0 == *b"GNRL"
    }
}