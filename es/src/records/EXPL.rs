use crate::dev::*;

define_record3! {
    "iden": b"EXPL";
    "name": Explosion;
    "fields": [
        EditorId;
        FullName;
        ModelData;
        ObjectBounds;
        b"DATA", Data, ExplosionData;
        b"EITM", ObjectEffect, FormId;
        b"MNAM", ImageSpaceModifier, FormId;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct ExplosionData {
    pub light: FormId,
    pub sound1: FormId,
    pub sound2: FormId,
    pub impact_data_set: FormId,
    pub placed_object: FormId,
    pub spawn_projectile: FormId,
    pub force: f32,
    pub damage: f32,
    pub inner_radius: f32,
    pub outer_radius: f32,
    pub image_space_radius: f32,
    pub vertical_offset_multiplier: f32,
    pub flags: u32,
    /// The fields from here on were added over time
    pub sound_level: Option<u32>,
    pub placed_object_fade_delay: Option<f32>,
    pub stagger: Option<u32>,
    pub spawn_position: Option<[f32; 3]>,
    pub spawn_spread_degrees: Option<f32>,
    pub spawn_count: Option<u32>,
}
