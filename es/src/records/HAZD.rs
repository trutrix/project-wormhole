use crate::dev::*;

define_record3! {
    "iden": b"HAZD";
    "name": Hazard;
    "fields": [
        EditorId;
        FullName;
        ModelData;
        ObjectBounds;
        b"DNAM", Data, HazardData;
        b"MNAM", ImageSpaceModifier, FormId;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct HazardData {
    pub limit: u32,
    pub radius: f32,
    pub lifetime: f32,
    pub image_space_radius: f32,
    pub target_interval: f32,
    pub flags: u32,
    pub effect: FormId,
    pub light: FormId,
    pub impact_data_set: FormId,
    pub sound: FormId,
    pub full_effect_radius: f32,
    pub taper_weight: f32,
    pub taper_curse: f32,
}
