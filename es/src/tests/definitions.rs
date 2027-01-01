//! Compares the field definitions with the field sizes found in the real Fallout4.esm.

use std::collections::BTreeMap;

use crate::{dev::*, es::{check::FieldCheck, es_record::check_field}};

#[test]
fn definitions_match_field_sizes() {
    let dump: BTreeMap<String, BTreeMap<String, Vec<usize>>> = serde_json::from_str(include_str!("../Fallout4.fields_dump.json")).unwrap();
    let code = |s: &str| FourCC(s.as_bytes().try_into().unwrap());
    let mut problems = Vec::new();

    for (record, fields) in &dump {
        for (field, sizes) in fields {
            // Counted lists, where a buffer of zeros does not fill the whole field
            if (record == "DEBR" && field == "DATA") || matches!(field.as_str(), "VMAD" | "MODT" | "MO2T" | "MO3T" | "MO4T" | "MO5T" | "DMDT" | "OBTS") || (record == "OMOD" && field == "DATA") || matches!((record.as_str(), field.as_str()), ("AMMO" | "PROJ", "NAM2")) {
                continue;
            }

            for size in sizes {
                match check_field(&code(record), &code(field), &vec![0; *size]) {
                    FieldCheck::Ok => {}
                    // Some RACE fields mean different things in different places, and most IMAD fields
                    // are animation curves with binary names. They are kept as unhandled bytes.
                    FieldCheck::Undefined if matches!(record.as_str(), "RACE" | "IMAD") => {}
                    problem => problems.push(format!("{record}.{field}: {problem:?} with {size} bytes")),
                }
            }
        }
    }

    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}
