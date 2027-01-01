use crate::dev::*;

define_record3! {
    "iden": b"IPCT";
    "name": Impact;
    "fields": [
        EditorId;
        ModelData;
        b"DATA", Data, ImpactData;
        b"DNAM", TextureSet1, FormId;
        b"ENAM", TextureSet2, FormId;
        b"FNAM", FootstepMaxParticleDistribution, f32;
        b"DODT", DecalData, DecalData;
        b"SNAM", Sound1, FormId;
        b"NAM1", Sound2, FormId;
        b"NAM2", SoundHazard, FormId;
        b"NAM3", FootstepExplosion, FormId;
    ]
}



#[derive(Debug, NomLE, PartialEq)]
pub struct ImpactData {
    pub effect_duration: f32,
    pub effect_orientation: u32,
    pub angle_threshold: f32,
    pub placement_radius: f32,
    pub sound_level: u32,
    pub no_decal_data: u8,
    pub impact_result: u8,
    pub unused: [u8; 2],
}
