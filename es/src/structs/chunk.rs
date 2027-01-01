use crate::{dev::*, es::es_object::OBJECT_HEADER_SIZE};

// ====================================================================================================

/// Top level data pointer
#[derive(Debug)]
pub struct ESMChunk<'es> {
    pub data: &'es[u8]
}

// ====================================================================================================

impl<'es> Parse<&'es[u8]> for ESMChunk<'es> {
    fn parse(i: &'es[u8]) -> IResult<&'es[u8], Self, nom::error::Error<&'es[u8]>> {
        let (i, chunk) = alloc_chunk(i)?;
        Ok((i, chunk))
    }
}

// ====================================================================================================

pub fn alloc_chunk<'es>(i: &'es [u8]) -> IResult<&'es [u8], ESMChunk<'es>> {
    let (rest, iden) = FourCC::parse(i)?;
    let (_, size) = u32::parse_le(rest)?;

    let total = match &iden.0 {
        // The size of a record does not include its header
        b"TES4" => size as usize + OBJECT_HEADER_SIZE,
        // An empty group can have a size of zero, but the header is still there
        b"GRUP" => (size as usize).max(OBJECT_HEADER_SIZE),
        // Nothing else can appear at the top of a file
        _ => return Err(nom::Err::Error(nom::error::Error::new(i, nom::error::ErrorKind::Tag)))
    };

    let (i, data) = take(total)(i)?;
    Ok((i, ESMChunk { data }))
}

// ====================================================================================================

/// The first chunk is always the file header
pub fn get_file_chunks<'es>(i: &'es [u8]) -> IResult<&'es [u8], Vec<ESMChunk<'es>>> {
    if !i.starts_with(b"TES4") {
        return Err(nom::Err::Error(nom::error::Error::new(i, nom::error::ErrorKind::Tag)));
    }

    Ok((&[], parse_all(ESMChunk::parse, i)?))
}

// ====================================================================================================