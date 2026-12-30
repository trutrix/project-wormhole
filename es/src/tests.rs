#![allow(unused)]
use std::{
    collections::{HashMap, HashSet},
    fs::{DirEntry, File},
    os::raw,
    path::PathBuf,
    str::FromStr,
};

use comfy_table::presets::UTF8_FULL;
use project_wormhole_test_support::game_files::{fnv_data, fo4_data};
use nom_derive::{Parse, nom::multi::many0};

use std::any::Any;

use crate::{
    dev::GroupLabel,
    es::{
        es_object::{ESObject, parse_es_object},
        es_record::{ESRecord, ESRecordTyped},
        full::ESFull,
        mapped::ESMapped,
        raw::ESRaw,
    },
    records::all::*,
    structs::{chunk::get_file_chunks, es_object::RawESObject},
};

// ===================================================================================================
// Test Parameters
// ===================================================================================================

const FO4_ESM: &str = "Fallout4.esm";

const DUMP_TARGET: &str = "ccBGSFO4110-WS_Enclave.esl";

// ===================================================================================================
// Tests
// ===================================================================================================

#[test]
#[ignore = "reads game files, see README"]
fn test_all() {
    for dir in [fo4_data(), fnv_data()].into_iter().flatten() {
        test_es_dir(dir.to_str().unwrap());
    }
}

// ===================================================================================================

#[test]
#[ignore = "reads game files, see README"]
fn dump_main() {
    let Some(dir) = fo4_data() else { return };
    let file = std::fs::read(dir.join(FO4_ESM)).unwrap();
    let esm = ESRaw::parse_as_objects(&file, 1).unwrap().1;

    for o in &esm.objects {
        match o {
            RawESObject::Record(raw_record) => {
                o.print_header_info(0);
            }
            RawESObject::Group(group) => {
                o.print_header_info(0);
                println!("  Objects: {}", o.get_object_count());
                match group.header.label {
                    GroupLabel::Top(four_cc) => match &four_cc.0 {
                        b"WRLD" => {
                            for w in &group.data {
                                match w {
                                    RawESObject::Record(raw_record) => {
                                        w.print_header_info(2);
                                    }
                                    RawESObject::Group(group) => {
                                        w.print_header_info(4);
                                        for wc in &group.data {
                                            wc.print_header_info(6);
                                            match wc {
                                                RawESObject::Record(raw_record) => {}
                                                RawESObject::Group(group) => {
                                                    for ecb in &group.data {
                                                        ecb.print_header_info(8);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        b"CELL" => {}

                        _ => {}
                    },

                    _ => {
                        panic!("Uneexpected group encountered.")
                    }
                }
            }
        }
    }
}

// ===================================================================================================

#[test]
#[ignore = "reads game files, see README"]
fn test_esm_full() {
    let Some(dir) = fo4_data() else { return };
    let data = std::fs::read(dir.join(FO4_ESM)).unwrap();
    let esm = ESFull::parse_mt(&data).unwrap().1;
}

// ===================================================================================================

#[cfg(feature = "speedy")]
#[test]
fn test_speedy() {
    let Some(dir) = fo4_data() else { return };
    let data = std::fs::read(dir.join(FO4_ESM)).unwrap();
    let header = ESObject::read_from_buffer(&data).unwrap();
}

// ===================================================================================================

#[cfg(not(feature = "speedy"))]
#[test]
#[ignore = "speedy disabled"]
fn test_speedy() {}

// ===================================================================================================

#[test]
#[ignore = "reads game files, see README"]
fn test_es_object() {
    let Some(dir) = fo4_data() else { return };
    let data = std::fs::read(dir.join(FO4_ESM)).unwrap();
    let start = std::time::Instant::now();
    let (i, header) = many0(parse_es_object)(&data).unwrap();
    let elapsed = start.elapsed();
    println!("{:#?}", header);
    println!("{:?}", elapsed);
}

// ===================================================================================================
// Test Utility functions
// ===================================================================================================

fn get_targets_in_dir(path: &str) -> Vec<DirEntry> {
    let mut filtered = Vec::new();
    let entries =
        std::fs::read_dir(path).expect(format!("Could not read directory: {}", path).as_str());

    for entry in entries {
        if let Ok(de) = entry {
            if de
                .path()
                .extension()
                .is_some_and(|f| crate::dev::TARGET_EXTS.contains(&f.to_str().unwrap()))
            {
                filtered.push(de);
            }
        }
    }

    filtered
}

// ===================================================================================================

fn test_es_dir(path: &str) {
    use std::io::Read;

    let entries = get_targets_in_dir(path);
    let mut table = comfy_table::Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec![
        "File",
        "Benchmark",
        "Objects (Header)",
        "Objects (Parsed)",
    ]);

    for entry in entries {
        if let Ok(mut file) = File::open(entry.path()) {
            let mut buf = Vec::new();

            if let Ok(file_size) = file.read_to_end(&mut buf) {
                let start = std::time::Instant::now();

                if let Ok((_, esm)) = ESRaw::parse_as_objects(&buf, 1) {
                    let end = start.elapsed();

                    table.add_row(vec![
                        entry.path().file_name().unwrap().to_str().unwrap(),
                        format!("{:?}", end).as_str(),
                        format!("{:?}", esm.header.get_object_count().unwrap_or(&0)).as_str(),
                        format!("{}", esm.get_full_object_count()).as_str(),
                    ]);
                } else {
                    table.add_row(vec![
                        entry.path().file_name().unwrap().to_str().unwrap(),
                        "Failure",
                        "Failure",
                        "Failure",
                    ]);
                }
            } else {
                println!("Could not READ file: {:?}", entry.path().file_name());
            }
        } else {
            println!("{:?}", entry);
        }
    }
    println!("{}", table);
}
