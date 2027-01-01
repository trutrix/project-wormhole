#![allow(unused_imports)]
use std::{io::Write, path::Path};

use crate::dev::*;

const OUT_DIR: &str = "./out/";


/// Read a loose file, or take it from a game archive if the FO4_DATA_DIR environment variable is set
fn read_game_file(archive: &str, name: &str, loose: &str) -> Vec<u8> {
    match std::env::var_os("FO4_DATA_DIR") {
        Some(dir) => {
            let path = std::path::Path::new(&dir).join(archive);
            project_wormhole_ba2::archive::BA2Archive::open(path.to_str().unwrap()).unwrap().read_file(name).unwrap()
        }
        None => std::fs::read(loose).unwrap()
    }
}

#[test]
pub fn dev_test() {

    use simplelog::*;
    use std::fs::File;
    use log::*;

    CombinedLogger::init(
        vec![
            TermLogger::new(LevelFilter::Info, Config::default(), TerminalMode::Mixed, ColorChoice::Auto),
            WriteLogger::new(LevelFilter::Debug, Config::default(), File::create("./nif.log").unwrap()),
        ]
    ).unwrap();


    const PATH: &str = ".\\Meshes\\Actors\\Deathclaw\\Deathclaw.nif";
    const SKEL: &str = ".\\Meshes\\Actors\\Deathclaw\\CharacterAssets\\skeleton.nif";

    let mut file = NifFileV3::parse(&read_game_file("Fallout4 - Meshes.ba2", &PATH[2..], PATH)).unwrap().1;
    
    debug!("{:#?}", file);

    for block in &file.raw_blocks {
        match block {
            NifBlock::BSShaderTextureSet(tset) => {
                debug!("{:#?}", tset);
            }
            _ => {}
        }
    }

    

    //debug!("{:#?}", file.header);

    let skel = NifFileV3::parse(&read_game_file("Fallout4 - Meshes.ba2", &SKEL[2..], SKEL)).unwrap().1;

    let (gltf, bin_data) = file.to_gltf("Deathclaw".to_string(), Some(&skel));



    let path = Path::new(OUT_DIR).join("deathclaw.gltf");
    std::fs::create_dir_all(OUT_DIR).unwrap();
    let mut file = File::create(&path).unwrap();
    let mut bin = File::create(path.with_extension("bin")).unwrap();

    file.write_all(gltf.to_string_pretty().unwrap().as_bytes()).unwrap();
    bin.write_all(&bin_data).unwrap();
    

}

/*
//#[test]
pub fn test_all_in_archive() {
    use ba2::prelude::*;
    use simplelog::*;
    use std::fs::File;


    CombinedLogger::init(
        vec![
            TermLogger::new(LevelFilter::Info, Config::default(), TerminalMode::Mixed, ColorChoice::Auto),
            WriteLogger::new(LevelFilter::Debug, Config::default(), File::create("./nif.log").unwrap()),
        ]
    ).unwrap();

    if let Ok(mut ba2) = GeneralArchive::open("D:\\SteamLibrary\\steamapps\\common\\Fallout 4\\Data\\Fallout4 - Meshes.ba2") {

        let names = ba2.entries.clone();

        for (name, _entry) in names {
            if name.ends_with(".nif") {
                if let Ok(data) = &ba2.read_file(name.as_str()) {
                    if let Ok((_data, nif)) = NifFile::parse(&data) {

                        let full = OUT_DIR.to_string() + &name.replace(".nif", ".gltf");

                        let path = Path::new(&full);
                        
                        
                        info!("Writing \"{}\"", path.to_string_lossy().to_string());

                        std::fs::create_dir_all(path.parent().unwrap()).unwrap();

                        if let Ok(mut file) = std::fs::File::create(path.to_string_lossy().to_string()) {
                            if let Ok(model) = Model::try_from(nif) {
                                let (root, bin_data) = model.to_gltf(path.file_stem().unwrap().to_string_lossy().to_string());

                                let mut bin = std::fs::File::create(path.with_extension("bin")).unwrap();

                                file.write_all(root.to_string_pretty().unwrap().as_bytes()).unwrap();
                                bin.write_all(&bin_data).unwrap();
                            } else {
                                error!("Failed to convert \"{}\"", name);
                            }
                        } else {
                            error!("Failed to write \"{}\"", name);
                        }

                        

                        
                    } else {
                        error!("Failed to parse \"{}\"", name);
                    }
                } else {
                    debug!("Failed to read \"{}\"", name);
                }

            } else {
                debug!("Skipping \"{}\"", name);
            }
        }

    } else {
        panic!("Failed to open archive");
    }

}
*/

// ================================================================================
// Files built in memory, so no game files are needed
// ================================================================================

fn sized(s: &str) -> Vec<u8> {
    [&(s.len() as u32).to_le_bytes()[..], s.as_bytes()].concat()
}

/// Flatten little endian u32 values
fn ints(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn floats(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn nif(blocks: &[(&str, Vec<u8>)], strings: &[&str]) -> Vec<u8> {
    let mut out = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();
    out.extend(0x14020007u32.to_le_bytes());
    out.push(1);
    out.extend(ints(&[12, blocks.len() as u32, 130]));
    out.extend([0; 4]); // Author, process script, export script, max file path

    // One type for each block is allowed, even if they repeat
    out.extend((blocks.len() as u16).to_le_bytes());
    blocks.iter().for_each(|(type_, _)| out.extend(sized(type_)));
    (0..blocks.len() as u16).for_each(|i| out.extend(i.to_le_bytes()));
    blocks.iter().for_each(|(_, data)| out.extend((data.len() as u32).to_le_bytes()));

    out.extend(ints(&[strings.len() as u32, 64]));
    strings.iter().for_each(|s| out.extend(sized(s)));
    out.extend(ints(&[0]));
    blocks.iter().for_each(|(_, data)| out.extend(data));
    out.extend(ints(&[1, 0])); // Footer with one root
    out
}

fn av_object() -> Vec<u8> {
    let transform = floats(&[1.0, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0]);
    [ints(&[0, 0, u32::MAX, 14]), transform, ints(&[u32::MAX])].concat()
}

fn node(children: &[u32]) -> Vec<u8> {
    [av_object(), ints(&[children.len() as u32]), ints(children)].concat()
}

#[test]
fn known_blocks() {
    let text_keys = [ints(&[1, 2]), floats(&[0.0]), ints(&[0]), floats(&[1.5]), ints(&[1])].concat();
    let connect_point = [ints(&[1, 1]), sized("parent"), sized("P-Barrel"), floats(&[1.0, 0.0, 0.0, 0.0, 4.0, 5.0, 6.0, 1.0])].concat();

    let data = nif(&[
        ("BSFadeNode", node(&[1, 2])),
        ("NiNode", node(&[])),
        ("BSOrderedNode", [node(&[]), vec![0; 17]].concat()),
        ("NiStringExtraData", ints(&[0, 1])),
        ("NiTextKeyExtraData", text_keys),
        ("BSConnectPoint::Parents", connect_point),
        ("BSConnectPoint::Children", [ints(&[1]), vec![1], ints(&[1]), sized("C-Barrel")].concat()),
        ("bhkPhysicsSystem", [ints(&[3]), vec![7, 8, 9]].concat()),
        ("NiTransformInterpolator", vec![0; 36]),
        ("NiFloatData", ints(&[0])),
    ], &["Root", "End"]);

    let (footer, file) = NifFile::parse(&data).unwrap();
    assert_eq!(footer.len(), 8);
    assert_eq!(file.blocks.len(), 10);

    for (index, block) in file.blocks.iter().enumerate() {
        assert!(!matches!(block, NifBlock::Unhandled { .. }), "block {index} is unhandled");
    }

    let NifBlock::NiNode(root) = &file.blocks[0] else { panic!("expected a node") };
    assert_eq!(root.children, [1, 2]);
    assert_eq!(file.header.get_block_type(0), Ok("BSFadeNode"));

    let NifBlock::NiTextKeyExtraData(keys) = &file.blocks[4] else { panic!("expected text keys") };
    assert_eq!(file.header.get_string(keys.text_keys[1].value as usize), Ok("End"));
    assert_eq!(keys.text_keys[1].time, 1.5);

    let NifBlock::BSConnectPointParents(points) = &file.blocks[5] else { panic!("expected connect points") };
    assert_eq!(points.points[0].name.0, "P-Barrel");

    let (_, v3) = NifFileV3::parse(&data).unwrap();
    assert_eq!(v3.nodes.len(), 2);
}

#[test]
fn bad_blocks_do_not_stop_the_file() {
    let data = nif(&[
        ("SomethingNew", vec![1, 2, 3]),
        ("NiNode", vec![1, 2]), // Too short
        ("NiNode", node(&[])),
    ], &["Root"]);
    let (_, file) = NifFile::parse(&data).unwrap();

    assert!(matches!(&file.blocks[0], NifBlock::Unhandled { block_type, data } if block_type == "SomethingNew" && data == &[1, 2, 3]));
    assert!(matches!(&file.blocks[1], NifBlock::Unhandled { block_type, data } if block_type == "NiNode" && data == &[1, 2]));
    assert!(matches!(&file.blocks[2], NifBlock::NiNode(_)));
}

#[test]
fn truncated_files_are_errors() {
    let data = nif(&[("NiNode", node(&[]))], &["Root"]);
    for end in 0..data.len() - 8 {
        assert!(NifFile::parse(&data[..end]).is_err());
        assert!(NifFileV3::parse(&data[..end]).is_err());
    }
}
