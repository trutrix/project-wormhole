use crate::{dev::*, groups::cell_children::CellChildItem};

// ====================================================================================================

#[derive(Debug)]
pub struct CellTemporaryChildren {
    pub header: GroupHeader,
    pub children: Vec<CellChildItem>
}

// ====================================================================================================

impl Parse<&[u8]> for CellTemporaryChildren {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {

        //println!("    Parsing temporary children...");

        // Parse header and raw data pointer
        let (i, (header, raw)) = alloc_group(i)?;

        //println!("      Allocated");

        // Parse all child items from remaining raw data
        let children = parse_all(CellChildItem::parse, raw)?;

        Ok((i, Self { header, children }) )
    }
}