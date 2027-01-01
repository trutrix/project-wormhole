use crate::dev::*;

define_record3! {
    "iden": b"CAMS";
    "name": CameraShot;
    "fields": [
        EditorId;
        ModelData;
        Condition;
        b"DATA", CameraShotData, CameraShotData;
        b"MNAM", ImageSpaceModifier, FormId;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct CameraShotData {
    pub action: u32,
    pub location: u32,
    pub target: u32,
    pub flags: u32,
    pub player_time_multiplier: f32,
    pub target_time_multiplier: f32,
    pub global_time_multiplier: f32,
    pub max_time: f32,
    pub min_time: f32,
    pub target_percent_between_actors: f32,
    pub near_target_distance: f32,
    pub location_spring: Option<f32>,
    pub target_spring: Option<f32>,
    pub rotation_offset: Option<[f32; 3]>,
}
