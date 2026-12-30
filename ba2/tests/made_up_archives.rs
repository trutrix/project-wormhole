//! Tests on small archives built in code, so they run without a game installed.

use project_wormhole_ba2::archive::{BA2Archive, BA2ArchiveGroup};
use project_wormhole_test_support::{TempDir, archive};
use std::io::ErrorKind;

const MESH: &[u8] = b"pretend this is a mesh, mesh, mesh, mesh, mesh";

#[test]
fn general_archive_returns_plain_and_compressed_files() {
    // Version 1 is the original release, 7 and 8 came with the next-gen update.
    for version in [1, 7, 8] {
        let dir = TempDir::new();
        let files = [("Meshes\\A.nif", MESH, true), ("Meshes\\B.txt", &b"plain"[..], false)];
        let path = dir.write("test.ba2", &archive::general(version, &files));

        let mut ba2 = BA2Archive::open(&path).unwrap();
        assert_eq!(ba2.header.version, version);
        assert!(ba2.header.is_general_archive());
        assert_eq!(ba2.files.len(), 2);
        assert_eq!(ba2.read_file("Meshes\\A.nif").unwrap(), MESH);
        assert_eq!(ba2.read_file("Meshes\\B.txt").unwrap(), b"plain");
    }
}

#[test]
fn file_names_ignore_case_and_slash_direction() {
    let dir = TempDir::new();
    let path = dir.write("test.ba2", &archive::general(1, &[("Meshes\\A.nif", MESH, true)]));
    let mut ba2 = BA2Archive::open(&path).unwrap();
    assert_eq!(ba2.read_file("./meshes/a.NIF").unwrap(), MESH);
}

#[test]
fn missing_file_is_not_found() {
    let dir = TempDir::new();
    let path = dir.write("test.ba2", &archive::general(1, &[("a.txt", b"a", false)]));
    let error = BA2Archive::open(&path).unwrap().read_file("b.txt").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn texture_archive_returns_a_dds_file() {
    const BC1_UNORM: u8 = 71;
    let pixels = [9u8; 8]; // one 4x4 BC1 block
    let dir = TempDir::new();
    let data = archive::texture("Textures\\A.DDS", 4, 4, BC1_UNORM, &pixels);
    let path = dir.write("test.ba2", &data);

    let mut ba2 = BA2Archive::open(&path).unwrap();
    assert!(ba2.header.is_texture_archive());

    let dds = ba2.read_file("textures/a.dds").unwrap();
    assert!(dds.starts_with(b"DDS "));
    assert_eq!(dds[12..16], 4u32.to_le_bytes(), "height");
    assert_eq!(dds[16..20], 4u32.to_le_bytes(), "width");
    assert!(dds.ends_with(&pixels));
}

#[test]
fn group_finds_files_across_archives() {
    let dir = TempDir::new();
    dir.write("one.ba2", &archive::general(1, &[("one.txt", b"1", false)]));
    dir.write("two.ba2", &archive::general(1, &[("two.txt", b"2", false)]));
    dir.write("notes.txt", b"not an archive");

    let mut group = BA2ArchiveGroup::open_all(dir.path().to_path_buf()).unwrap();
    assert_eq!(group.archives.len(), 2);
    assert_eq!(group.read_file("one.txt").unwrap(), b"1");
    assert_eq!(group.read_file("two.txt").unwrap(), b"2");
}
