use crate::dev::*;

define_record3! {
    "iden": b"DEBR";
    "name": Debris;
    "fields": [
        EditorId;
        ModelData;
        b"DATA", Data, DebrisData;
    ]
}



// This is probably wrong
#[derive(Debug, PartialEq)]
pub struct DebrisData {
    pub percentage: u8,
    pub model_path: ESMString,
    pub flags: u8
}

impl Parse<&[u8]> for DebrisData {
    fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        let (i, percentage) = le_u8(i)?;
        // The path is null-terminated, with the flags after it
        let (i, path) = nom::bytes::complete::take_while(|b| b != 0)(i)?;
        let (i, _) = take(1usize)(i)?;
        let (i, flags) = le_u8(i)?;
        Ok((i, Self { percentage, model_path: ESMString(String::from_utf8_lossy(path).to_string()), flags }))
    }
}
