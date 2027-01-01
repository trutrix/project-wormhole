//! Compares the record definitions with a real plugin, to find layouts that are missing or wrong.

use std::collections::BTreeMap;

use rayon::prelude::*;

use crate::{dev::*, es::es_object::split_objects};

// ====================================================================================================

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum FieldCheck {
    /// The definition used every byte
    Ok,
    /// The definition is too short
    UnusedBytes,
    /// The data did not match the definition
    Mismatch,
    /// The record has no definition for this field
    Undefined,
}

/// Implemented for every record by `define_record3!`
pub trait CheckField {
    /// Parse the data of one field, and return how well its definition fits
    fn check_field(iden: &FourCC, data: &[u8]) -> FieldCheck;
}

impl<F: CheckField> CheckField for Record<Vec<F>> {
    fn check_field(iden: &FourCC, data: &[u8]) -> FieldCheck {
        F::check_field(iden, data)
    }
}

// ====================================================================================================

/// How often a problem was found, and the size of the first field that had it
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Problem {
    pub count: usize,
    pub example_size: usize,
}

#[derive(Debug, Default)]
pub struct PluginReport {
    pub records: usize,
    pub fields: usize,
    /// By record, field and kind. Never has [FieldCheck::Ok].
    pub problems: BTreeMap<(String, String, FieldCheck), Problem>,
    /// Records with no definition at all
    pub undefined_records: BTreeMap<String, usize>,
    /// Records whose compressed data or field list could not be read
    pub broken_records: BTreeMap<String, usize>,
}

impl PluginReport {
    fn merge(mut self, other: Self) -> Self {
        self.records += other.records;
        self.fields += other.fields;
        for (key, problem) in other.problems {
            self.problems.entry(key).and_modify(|p| p.count += problem.count).or_insert(problem);
        }
        for (key, count) in other.undefined_records {
            *self.undefined_records.entry(key).or_default() += count;
        }
        for (key, count) in other.broken_records {
            *self.broken_records.entry(key).or_default() += count;
        }
        self
    }

    fn add_record(&mut self, raw: &[u8]) {
        self.records += 1;
        let name = String::from_utf8_lossy(&raw[..4]).to_string();

        let Ok((_, (header, data))) = alloc_record(raw) else {
            *self.broken_records.entry(name).or_default() += 1;
            return;
        };

        if !super::es_record::is_defined(&header.iden) {
            *self.undefined_records.entry(name).or_default() += 1;
            return;
        }

        let decompressed;
        let mut data = data;
        if header.flags.is_compressed() {
            match decompress_record(data) {
                Ok(d) => decompressed = d,
                Err(_) => {
                    *self.broken_records.entry(name).or_default() += 1;
                    return;
                }
            }
            data = &decompressed;
        }

        while !data.is_empty() {
            let Ok((rest, (field, field_data))) = alloc_field(data) else {
                *self.broken_records.entry(name).or_default() += 1;
                return;
            };
            data = rest;
            self.fields += 1;

            let check = super::es_record::check_field(&header.iden, field.iden(), field_data);
            if check != FieldCheck::Ok {
                let key = (name.clone(), String::from_utf8_lossy(&field.iden().0).to_string(), check);
                self.problems.entry(key)
                    .and_modify(|p| p.count += 1)
                    .or_insert(Problem { count: 1, example_size: field_data.len() });
            }
        }
    }
}

// ====================================================================================================

fn collect_records<'a>(i: &'a [u8], out: &mut Vec<&'a [u8]>) -> Result<(), nom::Err<nom::error::Error<&'a [u8]>>> {
    for object in split_objects(i)? {
        if object.starts_with(b"GRUP") {
            collect_records(&object[24..], out)?;
        } else {
            out.push(object);
        }
    }
    Ok(())
}

/// Check every field of every record. Only an unreadable group structure is an error.
pub fn check_plugin(i: &[u8]) -> Result<PluginReport, nom::Err<nom::error::Error<&[u8]>>> {
    let mut records = Vec::new();
    collect_records(i, &mut records)?;

    Ok(records.par_iter()
        .fold(PluginReport::default, |mut report, raw| {
            report.add_record(raw);
            report
        })
        .reduce(PluginReport::default, PluginReport::merge))
}
