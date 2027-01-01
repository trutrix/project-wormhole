#![allow(unused_imports)]
use std::{path::PathBuf, str::FromStr};

use project_wormhole_shared::structs::fourcc::FourCC;

use super::dev::*;

/// The game folder. It can be changed with the FO4_DATA_DIR environment variable.
fn fo4_data_dir() -> std::path::PathBuf {
    std::env::var_os("FO4_DATA_DIR").map(std::path::PathBuf::from)
        .unwrap_or_else(|| "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Fallout 4\\Data".into())
}

#[test]
#[ignore = "Long test, only run when needed"]
pub fn test_general_archive() {
    let path = fo4_data_dir().join("Fallout4 - Meshes.ba2");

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
#[ignore = "Long test, only run when needed"]
fn test_texture_archive() {
    use std::io::Write;
    let path = fo4_data_dir().join("Fallout4 - Textures4.ba2");
    let mut ba2 = BA2Archive::open(path.to_str().unwrap()).unwrap();
    println!("{:?}", ba2);

    let img = ba2.read_file(&"Textures\\Actors\\Alien\\Alien_01_D.DDS").unwrap();
    std::fs::File::create(&"out/Alien_01_D.DDS".to_lowercase()).unwrap().write_all(&img).unwrap();

    let all_files = ba2.read_all_files();
    println!("Files: {}", all_files.len());
    //println!("{:?}", file.files);
    //println!("File length: {}", data.len());

}

#[test]
fn test_archive_dir() {
    use std::io::Write;
    let path = fo4_data_dir();

    let start = std::time::Instant::now();
    let ba2 = BA2ArchiveGroup::open_all(path).unwrap();
    println!("Opened all BA2 in {:?}", start.elapsed());
    for a in ba2.archives {
        println!("File Count: {}", a.files.len());
    }
}

#[test]
#[ignore]
fn test_header_serialization() {
    let header = crate::header::BA2Header {
        id: FourCC(*b"BTDX"),
        version: 24,
        archive_type: FourCC(*b"DX10"),
        file_count: 100,
        name_table_offset: 2048,
        compression: 0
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

// ================================================================================
// Archives built in memory, so no game files are needed
// ================================================================================

const MIP_0: [u8; 32] = [1; 32];
const MIP_1: [u8; 8] = [2; 8];

fn zlib(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// Header, entries, data, and then the name table. `entries` gets the offset where the data starts.
fn archive(version: u32, compression: u32, type_: &[u8; 4], names: &[&str], entries_size: usize, entries: impl Fn(u64) -> Vec<u8>, data: &[u8]) -> Vec<u8> {
    let extra = match version {
        2 => vec![0xEE; 8],
        3 => [&[0xEE; 8][..], &compression.to_le_bytes()].concat(),
        _ => vec![]
    };
    let data_start = (24 + extra.len() + entries_size) as u64;
    let entries = entries(data_start);
    assert_eq!(entries.len(), entries_size);

    let mut out = [
        &b"BTDX"[..], &version.to_le_bytes(), type_, &(names.len() as u32).to_le_bytes(),
        &(data_start + data.len() as u64).to_le_bytes(), &extra, &entries, data
    ].concat();
    for name in names {
        out.extend((name.len() as u16).to_le_bytes());
        out.extend(name.as_bytes());
    }
    out
}

fn general(version: u32, compression: u32, packed: &[u8], unpacked_size: u32) -> Vec<u8> {
    let data = [b"plain", packed].concat();
    archive(version, compression, b"GNRL", &["Misc\\Plain.txt", "Misc\\Packed.txt"], 72, |start| {
        [(start, 0, 5), (start + 5, packed.len() as u32, unpacked_size)].iter().flat_map(|(offset, packed, unpacked)| {
            [&[0u8; 16][..], &offset.to_le_bytes(), &packed.to_le_bytes(), &unpacked.to_le_bytes(), &[0; 4]].concat()
        }).collect()
    }, &data)
}

/// The first mip level is packed, and the second one is not
fn texture(version: u32, compression: u32, packed: &[u8], format: u8) -> Vec<u8> {
    archive(version, compression, b"DX10", &["Textures\\Test_D.dds"], 24 + 48, |start| {
        let entry = [&[0u8; 12][..], &[0, 2], &24u16.to_le_bytes(), &8u16.to_le_bytes(), &8u16.to_le_bytes(), &[2, format, 0, 0]].concat();
        let chunk = |offset: u64, packed: usize, unpacked: usize, mip: u16| [
            &offset.to_le_bytes()[..], &(packed as u32).to_le_bytes(), &(unpacked as u32).to_le_bytes(),
            &mip.to_le_bytes(), &mip.to_le_bytes(), &[0; 4]
        ].concat();
        [entry, chunk(start, packed.len(), 32, 0), chunk(start + packed.len() as u64, 0, 8, 1)].concat()
    }, &[packed, &MIP_1].concat())
}

fn open(name: &str, data: &[u8]) -> Result<BA2Archive, std::io::Error> {
    let path = std::env::temp_dir().join(format!("wormhole-{}-{name}.ba2", std::process::id()));
    std::fs::write(&path, data).unwrap();
    let archive = BA2Archive::open(path.to_str().unwrap());
    let _ = std::fs::remove_file(path);
    archive
}

#[test]
fn general_archives_of_every_version() {
    let text = b"packed packed packed packed";
    let lz4 = lz4_flex::block::compress(text);

    for (version, compression, packed) in [(1, 0, zlib(text)), (2, 0, zlib(text)), (3, 0, zlib(text)), (3, 3, lz4), (8, 0, zlib(text))] {
        let data = general(version, compression, &packed, text.len() as u32);
        let mut ba2 = open(&format!("general-{version}-{compression}"), &data).unwrap();
        assert_eq!(ba2.files.len(), 2);
        assert_eq!(ba2.read_file("misc/plain.txt").unwrap(), b"plain");
        assert_eq!(ba2.read_file("Misc\\Packed.txt").unwrap(), text);
        assert!(ba2.read_file("missing.txt").is_err());
    }
}

#[test]
fn textures_have_every_mip_level() {
    for (version, compression, packed) in [(1, 0, zlib(&MIP_0)), (3, 3, lz4_flex::block::compress(&MIP_0))] {
        // 71 is BC1
        let mut ba2 = open(&format!("texture-{version}"), &texture(version, compression, &packed, 71)).unwrap();
        let dds = ba2.read_file("textures/test_d.dds").unwrap();
        assert!(dds.ends_with(&[&MIP_0[..], &MIP_1].concat()));
        let header = image_dds::ddsfile::Dds::read(dds.as_slice()).unwrap();
        assert_eq!((header.get_width(), header.get_height(), header.get_num_mipmap_levels()), (8, 8, 2));
    }
}

#[test]
fn bad_archives_are_errors() {
    let good = general(1, 0, &zlib(b"text"), 4);
    assert!(open("short", &good[..10]).is_err());
    assert!(open("entries", &good[..40]).is_err());
    assert!(open("magic", &[b"XXXX", &good[4..]].concat()).is_err());

    let mut ba2 = open("corrupt", &general(1, 0, &[9; 12], 4)).unwrap();
    assert!(ba2.read_file("misc/packed.txt").is_err());

    let mut ba2 = open("format", &texture(1, 0, &zlib(&MIP_0), 255)).unwrap();
    assert!(ba2.read_file("textures/test_d.dds").is_err());
}
