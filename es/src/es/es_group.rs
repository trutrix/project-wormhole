use crate::{
    dev::*,
    es::{
        es_object::{ESObject, OBJECT_HEADER_SIZE, parse_es_objects},
        es_record::ESVersionControl,
    },
    traits::ParseAllocated2,
};

// ====================================================================================================

/// A group, by the kind of its label. The content is always a list of objects, because what can
/// appear in a group differs between games.
#[derive(Debug)]
pub enum ESGroupTyped {
    Top(ESGroup),
    WorldChildren(ESGroup),
    InteriorCellBlock(ESGroup),
    InteriorCellSubBlock(ESGroup),
    ExteriorCellBlock(ESGroup),
    ExteriorCellSubBlock(ESGroup),
    CellChildren(ESGroup),
    TopicChildren(ESGroup),
    CellPersistentChildren(ESGroup),
    CellTemporaryChildren(ESGroup),
    CellVisibleDistantChildren(ESGroup),
    Unknown(ESGroup),
}

// ====================================================================================================

impl ESGroupTyped {
    pub fn group(&self) -> &ESGroup {
        match self {
            ESGroupTyped::Top(group)
            | ESGroupTyped::WorldChildren(group)
            | ESGroupTyped::InteriorCellBlock(group)
            | ESGroupTyped::InteriorCellSubBlock(group)
            | ESGroupTyped::ExteriorCellBlock(group)
            | ESGroupTyped::ExteriorCellSubBlock(group)
            | ESGroupTyped::CellChildren(group)
            | ESGroupTyped::TopicChildren(group)
            | ESGroupTyped::CellPersistentChildren(group)
            | ESGroupTyped::CellTemporaryChildren(group)
            | ESGroupTyped::CellVisibleDistantChildren(group)
            | ESGroupTyped::Unknown(group) => group,
        }
    }
}

// ====================================================================================================

impl nom_derive::Parse<&[u8]> for ESGroupTyped {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, (header, raw)) = alloc_group(i)?;
        let (_, group) = Self::parse_allocated2(header, raw)?;
        Ok((i, group))
    }
}

// ====================================================================================================

impl ParseAllocated2<ESGroupHeader, &[u8]> for ESGroupTyped {
    fn parse_allocated2(header: ESGroupHeader, raw: &[u8]) -> IResult<&[u8], Self> {
        let label = header.get_label();
        let (rest, group) = ESGroup::parse_allocated2(header, raw)?;

        let typed = match label {
            ESGroupLabel::Top(_) => ESGroupTyped::Top(group),
            ESGroupLabel::WorldChildren(_) => ESGroupTyped::WorldChildren(group),
            ESGroupLabel::InteriorCellBlock(_) => ESGroupTyped::InteriorCellBlock(group),
            ESGroupLabel::InteriorCellSubBlock(_) => ESGroupTyped::InteriorCellSubBlock(group),
            ESGroupLabel::ExteriorCellBlock(_) => ESGroupTyped::ExteriorCellBlock(group),
            ESGroupLabel::ExteriorCellSubBlock(_) => ESGroupTyped::ExteriorCellSubBlock(group),
            ESGroupLabel::CellChildren(_) => ESGroupTyped::CellChildren(group),
            ESGroupLabel::TopicChildren(_) => ESGroupTyped::TopicChildren(group),
            ESGroupLabel::CellPersistentChildren(_) => ESGroupTyped::CellPersistentChildren(group),
            ESGroupLabel::CellTemporaryChildren(_) => ESGroupTyped::CellTemporaryChildren(group),
            ESGroupLabel::CellVisibleDistantChildren(_) => ESGroupTyped::CellVisibleDistantChildren(group),
            ESGroupLabel::Unknown(_) => ESGroupTyped::Unknown(group),
        };

        Ok((rest, typed))
    }
}

// ====================================================================================================

impl ESObject for ESGroupTyped {
    fn header_size_value(&self) -> &u32 {
        &self.group().header.size
    }

    fn is_group(&self) -> bool {
        true
    }

    fn children(&self) -> &[Box<dyn ESObject>] {
        &self.group().items
    }

    fn as_group(&self) -> Option<&ESGroup> {
        Some(self.group())
    }
}

// ====================================================================================================

#[derive(Debug, Clone, NomLE)]
#[cfg_attr(feature = "speedy", derive(Readable, Writable))]
pub struct ESGroupHeader {
    /// Should always be ` b"GRUP" `
    pub iden: FourCC,
    /// Size INCLUDING header, unlike RecordHeader,
    pub size: u32,
    pub label_value: [u8; 4],
    pub label_type: u32,
    /// TODO: Groups appear to have different version control info
    pub version_control: ESVersionControl,
}

// ====================================================================================================

#[cfg(feature = "no_unsafe")]
impl From<ESObjectHeader> for ESGroupHeader {
    fn from(value: ESObjectHeader) -> Self {
        ESGroupHeader {
            iden: value.iden,
            size: value.size,
            label_value: value.data_1,
            label_type: u32::from_le_bytes(value.data_2),
            version_control: value.version_control,
        }
    }
}

// ====================================================================================================

impl ESGroupHeader {
    pub fn get_label(&self) -> ESGroupLabel {
        ESGroupLabel::from((self.label_value, self.label_type))
    }
}

// ====================================================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ESGroupLabel {
    Top(FourCC),
    WorldChildren(FormId),
    InteriorCellBlock(i32),
    InteriorCellSubBlock(i32),
    ExteriorCellBlock(CellLocation),
    ExteriorCellSubBlock(CellLocation),
    CellChildren(FormId),
    TopicChildren(FormId),
    CellPersistentChildren(FormId),
    CellTemporaryChildren(FormId),
    CellVisibleDistantChildren(FormId),
    Unknown([u8; 4]),
}

// ====================================================================================================

impl From<([u8; 4], u32)> for ESGroupLabel {
    fn from(value: ([u8; 4], u32)) -> Self {
        match value.1 {
            0 => ESGroupLabel::Top(FourCC(value.0)),
            1 => ESGroupLabel::WorldChildren(value.0.into()),
            2 => ESGroupLabel::InteriorCellBlock(i32::from_le_bytes(value.0)),
            3 => ESGroupLabel::InteriorCellSubBlock(i32::from_le_bytes(value.0)),
            4 => ESGroupLabel::ExteriorCellBlock(value.0.into()),
            5 => ESGroupLabel::ExteriorCellSubBlock(value.0.into()),
            6 => ESGroupLabel::CellChildren(value.0.into()),
            7 => ESGroupLabel::TopicChildren(value.0.into()),
            8 => ESGroupLabel::CellPersistentChildren(value.0.into()),
            9 => ESGroupLabel::CellTemporaryChildren(value.0.into()),
            10 => ESGroupLabel::CellVisibleDistantChildren(value.0.into()),
            _ => ESGroupLabel::Unknown(value.0),
        }
    }
}

impl ESGroupHeader {
    /// Size of what follows the header. An empty group can have a size of zero.
    pub fn data_size(&self) -> usize {
        (self.size as usize).saturating_sub(OBJECT_HEADER_SIZE)
    }
}

// ====================================================================================================

pub fn alloc_group(i: &[u8]) -> IResult<&[u8], (ESGroupHeader, &[u8])> {
    let orig = i;
    let (i, header) = ESGroupHeader::parse(i)?;

    if &header.iden.0 != b"GRUP" {
        return Err(nom::Err::Error(nom::error::Error::new(
            orig,
            nom::error::ErrorKind::Tag,
        )));
    }

    let (i, raw) = take(header.data_size())(i)?;
    Ok((i, (header, raw)))
}

// ====================================================================================================

#[derive(Debug)]
pub struct ESGroup {
    pub header: ESGroupHeader,
    pub items: Vec<Box<dyn ESObject>>,
}

// ====================================================================================================

impl ParseAllocated2<ESGroupHeader, &[u8]> for ESGroup {
    fn parse_allocated2(header: ESGroupHeader, raw: &[u8]) -> IResult<&[u8], Self> {
        let (rest, items) = parse_es_objects(raw)?;
        Ok((rest, ESGroup { header, items }))
    }
}

// ====================================================================================================

/// A group whose content has not been parsed
pub struct ESGroupRaw<'es> {
    pub header: ESGroupHeader,
    pub data: &'es [u8],
}

impl<'es> Parse<&'es [u8]> for ESGroupRaw<'es> {
    fn parse(i: &'es [u8]) -> IResult<&'es [u8], Self, nom::error::Error<&'es [u8]>> {
        let (i, header) = ESGroupHeader::parse(i)?;
        let (i, raw) = take(header.data_size())(i)?;
        Ok((i, ESGroupRaw { header, data: raw }))
    }
}
