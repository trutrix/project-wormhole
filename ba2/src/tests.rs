#![allow(unused_imports)]
use std::{path::PathBuf, str::FromStr};

use project_wormhole_shared::structs::fourcc::FourCC;

use project_wormhole_test_support::game_files::fo4_data;

use super::dev::*;

#[test]
#[ignore = "reads game files, see README"]
pub fn test_general_archive() {
    let Some(dir) = fo4_data() else { return };
    let path = dir.join("Fallout4 - Meshes.ba2");

    let start = std::time::Instant::now();
    let mut ba2 = BA2Archive::open(path.to_str().unwrap()).unwrap();
    println!("Opened BA2 in {:?}", start.elapsed());

    let start = std::time::Instant::now();
    let all_files = ba2.read_all_files();
    println!("Read all files in {:?}", start.elapsed());

    println!("File Count: {}", all_files.len());
    //println!("{:?}", archive.files);
    //println!("{:?}", archive.files);
}


#[test]
#[ignore = "reads game files, see README"]
fn test_texture_archive() {
    use std::io::Write;
    let Some(dir) = fo4_data() else { return };
    let path = dir.join("Fallout4 - Textures4.ba2");
    let mut ba2 = BA2Archive::open(path.to_str().unwrap()).unwrap();
    println!("{:?}", ba2);

    let img = ba2.read_file(&"Textures\\Actors\\Alien\\Alien_01_D.DDS").unwrap();
    std::fs::create_dir_all("out").unwrap();
    std::fs::File::create(&"out/Alien_01_D.DDS".to_lowercase()).unwrap().write_all(&img).unwrap();

    let all_files = ba2.read_all_files();
    println!("Files: {}", all_files.len());
    //println!("{:?}", file.files);
    //println!("File length: {}", data.len());

}

#[test]
#[ignore = "reads game files, see README"]
fn test_archive_dir() {
    use std::io::Write;
    let Some(dir) = fo4_data() else { return };

    let start = std::time::Instant::now();
    let ba2 = BA2ArchiveGroup::open_all(dir).unwrap();
    println!("Opened all BA2 in {:?}", start.elapsed());
    for a in ba2.archives {
        println!("File Count: {}", a.files.len());
    }
}

#[test]
fn test_header_serialization() {
    let header = crate::header::BA2Header {
        id: FourCC(*b"BTDX"),
        version: 24,
        archive_type: FourCC(*b"DX10"),
        file_count: 100,
        name_table_offset: 2048
    };

    let serialized = serde_json::to_string(&header).unwrap();
    println!("Serialized: {}", serialized);

    let deserialized: crate::header::BA2Header = serde_json::from_str(&serialized).unwrap();
    println!("Deserialized: {:?}", deserialized);

    assert_eq!(header.id, deserialized.id);
    assert_eq!(header.version, deserialized.version);
    assert_eq!(header.archive_type, deserialized.archive_type);
    assert_eq!(header.file_count, deserialized.file_count);
    assert_eq!(header.name_table_offset, deserialized.name_table_offset);
}