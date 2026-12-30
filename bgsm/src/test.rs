use nom_derive::Parse;
use project_wormhole_ba2::archive::BA2Archive;
use project_wormhole_test_support::game_files::fo4_data;

use crate::BGSM;

/// A version 2 material (the Fallout 4 format) with every number and flag set to zero.
fn made_up_material() -> Vec<u8> {
    let text = |s: &str| [&(s.len() as u32 + 1).to_le_bytes()[..], s.as_bytes(), &[0]].concat();
    let mut data = b"BGSM".to_vec();
    data.extend(2u32.to_le_bytes()); // version
    data.extend(3u32.to_le_bytes()); // tile both ways
    data.extend([0; 45]); // rest of the shared part, up to the refraction power
    data.extend([0; 6]); // environment mapping and grayscale flags
    data.extend(text("test_d.dds"));
    data.extend(text("test_n.dds"));
    data.extend([0; 7 * 4]); // seven unused textures
    data.extend([0; 1 + 14]); // editor alpha flag, lighting options
    data.push(1); // specular enabled
    data.extend([0; 12 + 12]); // specular color and numbers
    data.extend([0; 24]); // wetness
    data.extend(text("template.bgsm"));
    data.extend([0; 2 + 4 + 2]); // emittance (off)
    data.extend([0; 1 + 6 + 2]); // back lighting, shadow flags, environment mapping
    data.extend([0; 1 + 12 + 4]); // hair, hair color, tree to tessellate
    data.extend([0; 20]); // displacement
    data.extend(1.5f32.to_le_bytes()); // grayscale to palette scale
    data.push(1); // skew specular alpha
    data
}

#[test]
fn reads_made_up_material() {
    let data = made_up_material();
    let (rest, bgsm) = BGSM::parse(&data).unwrap();

    assert!(rest.is_empty(), "{} bytes left over", rest.len());
    assert!(bgsm.base.is_bgsm());
    assert!(bgsm.base.tile_u() && bgsm.base.tile_v());
    assert_eq!(bgsm.diffuse_texture.as_deref(), Some("test_d.dds"));
    assert_eq!(bgsm.normal_texture.as_deref(), Some("test_n.dds"));
    assert_eq!(bgsm.glow_texture, None);
    assert!(bgsm.specular_enabled);
    assert_eq!(bgsm.root_material_path.as_deref(), Some("template.bgsm"));
    // The last fields only line up if everything before them was read correctly.
    assert_eq!(bgsm.grayscale_to_pallette_scale, 1.5);
    assert_eq!(bgsm.skew_specular_alpha, Some(true));
}

#[test]
fn rejects_other_files() {
    let mut data = made_up_material();
    data[..4].copy_from_slice(b"NOPE");
    assert!(BGSM::parse(&data).is_err());
}

#[test]
#[ignore = "reads game files, see README"]
fn test_bgsm() {
    let Some(dir) = fo4_data() else { return };
    let path = dir.join("Fallout4 - Materials.ba2");
    let mut ba2 = BA2Archive::open(path.to_str().unwrap()).unwrap();
    let data = ba2.read_file("Materials\\actors\\Deathclaw\\Deathclaw.BGSM").unwrap();

    let (rest, bgsm) = BGSM::parse(&data).unwrap();
    println!("{:#?}", bgsm);
    assert!(rest.is_empty(), "{} bytes left over", rest.len());
}
