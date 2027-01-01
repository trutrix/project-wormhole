use crate::{dev::*, records::all::{Dialog, DialogBranch, RawDialog, Scene}};

// ====================================================================================================


/// The children of a quest in Fallout 4: its dialog and scenes
pub type CellVisibleDistantChildren = Group<QuestChild>;

// ====================================================================================================

#[derive(Debug)]
pub enum QuestChild {
    Dialog(Dialog),
    DialogBranch(DialogBranch),
    Scene(Scene),
    Unhandled(Record<RawBytes>)
}

// ====================================================================================================

impl Parse<&[u8]> for QuestChild {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (_, next_id) = FourCC::parse(i)?;

        match &next_id.0 {
            b"DIAL" => Dialog::parse(i).map(|(i, r)| (i, Self::Dialog(r))),
            b"DLBR" => DialogBranch::parse(i).map(|(i, r)| (i, Self::DialogBranch(r))),
            b"SCEN" => Scene::parse(i).map(|(i, r)| (i, Self::Scene(r))),
            _ => Record::parse(i).map(|(i, r)| (i, Self::Unhandled(r)))
        }
    }
}

// ====================================================================================================

#[derive(Debug)]
pub struct RawCellVisibleDistantChildren<'es> {
    pub header: GroupHeader,
    pub items: Vec<RawCellVisibleDistantChild<'es>>
}

impl<'es> Parse<&'es[u8]> for RawCellVisibleDistantChildren<'es> {
    fn parse(i: &'es[u8]) -> IResult<&'es[u8], Self, nom::error::Error<&'es[u8]>> {
        let (i, (header, data)) = alloc_group(i)?;

        #[cfg(debug_assertions)]
        match header.label {
            GroupLabel::CellVisibleDistantChildren(_) => { }
            _ => {
                panic!("Unexpected group encountered. {:?}", header);
            }
        }

        let (_, items) = many0(RawCellVisibleDistantChild::parse)(data)?;

        Ok((i, Self { header, items }))
    }
}

// ====================================================================================================

#[derive(Debug)]
pub enum RawCellVisibleDistantChild<'es> {
    Dialog(RawDialog<'es>),
    DialogBranch(RawRecord<'es>),
    Scene(RawRecord<'es>)
}


impl<'es> Parse<&'es[u8]> for RawCellVisibleDistantChild<'es> {
    fn parse(i: &'es[u8]) -> IResult<&'es[u8], Self, nom::error::Error<&'es[u8]>> {
        let (_, next_id) = FourCC::parse(i)?;

        match &next_id.0 {
            b"DIAL" => {
                let (i, record) = RawDialog::parse(i)?;
                Ok((i, RawCellVisibleDistantChild::Dialog(record)))
            }
            b"DLBR" => {
                let (i, record) = RawRecord::parse(i)?;
                Ok((i, RawCellVisibleDistantChild::DialogBranch(record)))
            }
            b"SCEN" => {
                let (i, record) = RawRecord::parse(i)?;
                Ok((i, RawCellVisibleDistantChild::Scene(record)))
            }
            _ => {
                if next_id.0 == *b"GRUP" {
                    let (_, header) = GroupHeader::parse(i)?;
                    panic!("Wrong RawCellVisibleDistantChild encountered: {:?}" , header);
                } else {
                    let (_, header) = RecordHeader::parse(i)?;
                    panic!("Wrong RawCellVisibleDistantChild encountered: {:?}" , header);
                }
                
            }
        }

    }
}