use nom_derive::Parse;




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
fn test_bgsm() {
    let buffer = read_game_file(
        "Fallout4 - Materials.ba2",
        "Materials\\actors\\Deathclaw\\Deathclaw.BGSM",
        "C:\\Users\\trutr\\Desktop\\projects\\project-wormhole\\nif\\Materials\\actors\\Deathclaw\\Deathclaw.BGSM"
    );
    let (_, bgsm) = crate::BGSM::parse(&buffer).unwrap();
    println!("{:#?}", bgsm);
}

// ================================================================================
// Materials built in memory, so no game files are needed
// ================================================================================

#[derive(Default)]
struct Builder(Vec<u8>);

impl Builder {
    fn u8(mut self, value: u8) -> Self { self.0.push(value); self }
    fn zeros(mut self, count: usize) -> Self { self.0.extend(vec![0; count]); self }
    fn u32(mut self, value: u32) -> Self { self.0.extend(value.to_le_bytes()); self }
    fn f32(mut self, value: f32) -> Self { self.0.extend(value.to_le_bytes()); self }
    fn text(mut self, value: &str) -> Self {
        self.0.extend((value.len() as u32 + 1).to_le_bytes());
        self.0.extend(value.as_bytes());
        self.0.push(0);
        self
    }
    fn texts(self, values: &[&str]) -> Self { values.iter().fold(self, |b, v| b.text(v)) }

    fn base(magic: &[u8; 4], version: u32) -> Self {
        let b = Self(magic.to_vec()).u32(version).u32(3)
            .f32(0.0).f32(0.0).f32(1.0).f32(1.0).f32(0.5)
            .u8(0).u32(6).u32(7).u8(128)
            .zeros(11).f32(0.0);
        let b = if version < 10 { b.u8(1).f32(1.0) } else { b.u8(0) };
        let b = b.u8(0);
        if version >= 6 { b.u8(0xFF) } else { b }
    }
}

fn bgsm(version: u32) -> Vec<u8> {
    let b = Builder::base(b"BGSM", version).texts(&["diffuse", "normal", "spec", "emissive"]);
    let b = b.texts(if version > 2 { &["glow", "wrinkles", "specular", "lighting", "flow"] } else { &["envmap", "glow", "inner", "wrinkles", "displacement"] });
    let b = if version >= 17 { b.text("distance") } else { b };
    let b = b.u8(0);
    // Translucency, or rim lighting and subsurface lighting
    let b = if version >= 8 { b.zeros(3 + 12 + 4 + 4) } else { b.zeros(1 + 4 + 4 + 1 + 4) };
    let b = b.u8(1).zeros(12).f32(2.0).f32(0.75).f32(5.0);
    // Wetness
    let b = b.zeros(12);
    let b = if version < 10 { b.zeros(4) } else { b };
    let b = b.zeros(8);
    let b = if version > 2 { b.u8(1) } else { b };
    let b = if version >= 9 { b.u8(0).f32(0.0) } else { b };
    let b = b.text("root.bgsm").u8(0).u8(0).f32(1.5).zeros(2);
    let b = if version >= 12 { b.f32(0.0) } else { b };
    let b = if version >= 13 { b.zeros(13) } else { b };
    let b = if version < 8 { b.u8(0) } else { b };
    let b = b.zeros(6);
    let b = if version < 7 { b.zeros(2) } else { b };
    let b = b.zeros(1 + 12 + 4);
    let b = if version < 3 { b.zeros(20) } else { b };
    let b = b.f32(0.25).u8(1);
    if version >= 3 { b.u8(0).0 } else { b.0 }
}

#[test]
fn bgsm_versions() {
    for version in [2, 5, 7, 8, 9, 10, 12, 13, 17, 20] {
        let data = bgsm(version);
        let (rest, file) = crate::BGSM::parse(&data).unwrap_or_else(|e| panic!("version {version}: {e:?}"));
        assert_eq!(rest.len(), 0, "version {version}");
        assert_eq!(file.diffuse_texture.as_deref(), Some("diffuse"));
        assert_eq!(file.glow_texture.as_deref(), Some("glow"));
        assert_eq!(file.root_material_path.as_deref(), Some("root.bgsm"), "version {version}");
        assert_eq!(file.emittance_mult, 1.5);
        assert_eq!(file.grayscale_to_pallette_scale, 0.25);
        assert_eq!(file.pbr, (version > 2).then_some(true));

        for end in 0..data.len() {
            assert!(crate::BGSM::parse(&data[..end]).is_err());
        }
    }
}

fn bgem(version: u32, glass: u8) -> Vec<u8> {
    let b = Builder::base(b"BGEM", version).texts(&["base", "grayscale", "envmap", "normal", "mask"]);
    let b = if version >= 11 { b.texts(&["specular", "lighting", "glow"]) } else { b };
    let b = if version >= 21 { b.texts(&["scratch", "dirt"]).u8(glass) } else { b };
    let b = if version >= 10 { b.u8(1).f32(0.5) } else { b };
    let b = b.zeros(5).u8(1);
    let b = (1..=9).fold(b, |b, v| b.f32(v as f32));
    let b = b.u8(4).f32(100.0);
    let b = if version >= 11 { b.zeros(12) } else { b };
    let b = if version >= 15 { b.zeros(12) } else { b };
    let b = if version >= 16 { b.u8(1) } else { b };
    if version >= 20 { b.u8(1).0 } else { b.0 }
}

#[test]
fn bgem_versions() {
    for version in [2, 9, 10, 11, 15, 16, 20, 21] {
        let data = bgem(version, 0);
        let (rest, file) = crate::BGEM::parse(&data).unwrap_or_else(|e| panic!("version {version}: {e:?}"));
        assert_eq!(rest.len(), 0, "version {version}");
        assert_eq!(file.envmap_mask_texture.as_deref(), Some("mask"));
        assert_eq!(file.glow_texture.is_some(), version >= 11);
        assert!(file.soft_enabled);
        assert_eq!(file.base_color_scale, 4.0);
        assert_eq!(file.soft_depth, 100.0);
        assert_eq!(file.effect_pbr_specular, (version >= 20).then_some(true));
    }

    // Not supported yet, so it has to say so instead of returning wrong values
    assert!(crate::BGEM::parse(&bgem(21, 1)).is_err());
}

#[test]
fn material_types_are_not_mixed_up() {
    assert!(crate::BGSM::parse(&bgem(2, 0)).is_err());
    assert!(crate::BGEM::parse(&bgsm(2)).is_err());
}
