use rayon::prelude::*;

use crate::{
    dev::*,
    es::{
        es_group::{ESGroup, ESGroupHeader, ESGroupTyped},
        es_record::{ESRecordHeader, ESRecordTyped},
    },
    traits::{ParseAllocated, ParseAllocated2},
};

// ====================================================================================================

/// Group and record headers are the same size
pub const OBJECT_HEADER_SIZE: usize = 24;

// ====================================================================================================

/// Anything that can appear in a group: a record or another group
pub trait ESObject: Send + Sync {
    /// Number of objects in this tree, including this one
    fn object_count(&self) -> usize {
        1 + self.children().iter().map(|c| c.object_count()).sum::<usize>()
    }
    /// The size present in the header
    fn header_size_value(&self) -> &u32;
    /// Real size this object would occupy in memory
    fn header_real_size(&self) -> u32 {
        if self.is_group() {
            *self.header_size_value()
        } else {
            *self.header_size_value() + OBJECT_HEADER_SIZE as u32
        }
    }
    fn is_group(&self) -> bool;
    /// Direct children, in file order. Always empty for records.
    fn children(&self) -> &[Box<dyn ESObject>] {
        &[]
    }
    fn as_record(&self) -> Option<&ESRecordTyped> {
        None
    }
    fn as_group(&self) -> Option<&ESGroup> {
        None
    }
}

impl dyn ESObject {
    /// Call `f` for this record, or for every record inside this group at any depth
    pub fn for_each_record<'a>(&'a self, f: &mut dyn FnMut(&'a ESRecordTyped)) {
        if let Some(record) = self.as_record() {
            f(record);
        }
        for child in self.children() {
            child.for_each_record(f);
        }
    }
}

// ====================================================================================================

/// Split raw data into one slice per object, without parsing them
pub fn split_objects(mut i: &[u8]) -> Result<Vec<&[u8]>, nom::Err<nom::error::Error<&[u8]>>> {
    let mut chunks = Vec::new();

    while !i.is_empty() {
        let (rest, iden) = FourCC::parse(i)?;
        let (_, size) = le_u32(rest)?;

        let total = if &iden.0 == b"GRUP" {
            // An empty group can have a size of zero, but the header is still there
            (size as usize).max(OBJECT_HEADER_SIZE)
        } else {
            size as usize + OBJECT_HEADER_SIZE
        };

        let (rest, chunk) = take(total)(i)?;
        chunks.push(chunk);
        i = rest;
    }

    Ok(chunks)
}

// ====================================================================================================

/// Parse every object in `i`, using multiple threads
pub fn parse_es_objects(i: &[u8]) -> IResult<&[u8], Vec<Box<dyn ESObject>>> {
    let objects = split_objects(i)?
        .into_par_iter()
        .map(|chunk| parse_es_object(chunk).map(|(_, object)| object))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((&[], objects))
}

// ====================================================================================================

/// Custom parsing function if you do not know what the next object will be
pub fn parse_es_object(i: &[u8]) -> IResult<&[u8], Box<dyn ESObject>> {
    let (_, iden) = FourCC::parse(i)?;

    if &iden.0 == b"GRUP" {
        let (i, header) = ESGroupHeader::parse(i)?;
        let (i, raw) = take(header.data_size())(i)?;
        let (_, group) = ESGroupTyped::parse_allocated2(header, raw)?;
        Ok((i, Box::new(group)))
    } else {
        let (i, header) = ESRecordHeader::parse(i)?;
        let (i, raw) = take(header.size)(i)?;
        let record = ESRecordTyped::parse_allocated(header, raw).map_err(nom::Err::Error)?;
        Ok((i, Box::new(record)))
    }
}

// ====================================================================================================

impl std::fmt::Debug for dyn ESObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_group() {
            write!(
                f,
                "ESObject -> ESGroup {{ bytes: {:?}, object_count: {:?} }}",
                self.header_size_value(),
                self.object_count()
            )
        } else {
            write!(
                f,
                "ESObject -> ESRecord {{ bytes: {:?} }}",
                self.header_size_value()
            )
        }
    }
}

// ====================================================================================================

#[derive(Debug, PartialEq, Eq)]
pub enum ESError {
    NotImplemented,
    NotRecord,
    NotGroup,
}
