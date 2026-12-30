#![allow(unused_imports)]
use std::{io::Write, path::Path};

use project_wormhole_ba2::archive::BA2Archive;
use project_wormhole_test_support::game_files::fo4_data;

use crate::dev::*;

const OUT_DIR: &str = "./out/";


/// A Fallout 4 NIF holding a single empty node.
fn made_up_nif() -> Vec<u8> {
    let u32s = |values: &[u32]| values.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    let f32s = |values: &[f32]| values.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    let text = |s: &str| [&(s.len() as u32).to_le_bytes()[..], s.as_bytes()].concat();
    const NONE: u32 = u32::MAX;

    let node = [
        u32s(&[0, 0, NONE, 14]), // name, extra data count, controller, flags
        f32s(&[1.0, 2.0, 3.0]),  // translation
        f32s(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]), // rotation
        f32s(&[2.0]),            // scale
        u32s(&[NONE, 0]),        // collision object, child count
    ]
    .concat();

    [
        b"Gamebryo File Format, Version 20.2.0.7\n".to_vec(),
        u32s(&[0x1402_0007]),
        vec![1],                       // little endian
        u32s(&[12, 1, 130]),           // user version, block count, Fallout 4
        vec![0; 4],                    // four empty export strings
        1u16.to_le_bytes().to_vec(),   // block type count
        text("NiNode"),
        0u16.to_le_bytes().to_vec(),   // type of block 0
        u32s(&[node.len() as u32, 1, 4]), // size of block 0, string count, longest string
        text("Root"),
        u32s(&[0]),                    // group count
        node,
    ]
    .concat()
}

#[test]
fn reads_made_up_nif() {
    let data = made_up_nif();
    let (_, nif) = NifFileV3::parse(&data).unwrap();

    assert_eq!(nif.header.nif_version.to_string(), "20.2.0.7");
    assert_eq!(nif.header.bethesda_version, 130);
    assert_eq!(nif.raw_blocks.len(), 1);

    let node = nif.get_node_by_name("Root").expect("node not found by name");
    assert_eq!(node.av.translation.0.0.to_array(), [1.0, 2.0, 3.0]);
    assert_eq!(node.av.scale.0, 2.0);
    assert!(node.children.is_empty());
}

#[test]
#[ignore = "reads game files, see README"]
pub fn dev_test() {
    let Some(dir) = fo4_data() else { return };

    use simplelog::*;
    use std::fs::File;
    use log::*;

    CombinedLogger::init(
        vec![
            TermLogger::new(LevelFilter::Info, Config::default(), TerminalMode::Mixed, ColorChoice::Auto),
            WriteLogger::new(LevelFilter::Debug, Config::default(), File::create("./nif.log").unwrap()),
        ]
    ).unwrap();


    const PATH: &str = "Meshes\\Actors\\Deathclaw\\Deathclaw.nif";
    const SKEL: &str = "Meshes\\Actors\\Deathclaw\\CharacterAssets\\skeleton.nif";

    let archive = dir.join("Fallout4 - Meshes.ba2");
    let mut ba2 = BA2Archive::open(archive.to_str().unwrap()).unwrap();
    let nif_data = ba2.read_file(PATH).unwrap();
    let skel_data = ba2.read_file(SKEL).unwrap();

    let (_, file) = NifFileV3::parse(&nif_data).unwrap();
    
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

    let (_, skel) = NifFileV3::parse(&skel_data).unwrap();

    let (gltf, bin_data) = file.to_gltf("Deathclaw".to_string(), Some(&skel));



    std::fs::create_dir_all(OUT_DIR).unwrap();
    let path = Path::new(OUT_DIR).join("deathclaw.gltf");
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