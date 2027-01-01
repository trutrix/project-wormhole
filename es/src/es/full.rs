use rayon::prelude::*;

use crate::{dev::*, groups::prelude::TopGroup, records::all::FileHeader, structs::chunk::get_file_chunks};


#[derive(Debug)]
pub struct ESFull {
    pub header: FileHeader,
    pub groups: Vec<TopGroup>,
}

impl ESFull {
    pub fn parse_mt(i: &[u8]) -> IResult<&[u8], Self> {
        
        let (i, chunks) = get_file_chunks(i)?;

        let (_, header) = FileHeader::parse(chunks[0].data)?;

        let groups = chunks.par_iter().skip(1)
            .map(|chunk| TopGroup::parse(chunk.data).map(|(_, group)| group))
            .collect::<Result<Vec<_>, _>>()?;

        Ok((i, Self { header, groups}))

    }

    pub fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        let (i, header) = FileHeader::parse(i)?;
        let groups = parse_all(TopGroup::parse, i)?;
        Ok((&[], Self { header, groups}))
    }

    
}