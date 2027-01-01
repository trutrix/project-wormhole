use crate::dev::*;

// This record forgoes the usual fields in favor of a single DATA structure

define_record3! {
    "iden": b"AMDL";
    "name": AimModel;
    "fields": [
        EditorId;
        b"DNAM", AimModelData, AimModelData;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct AimModelData {
    pub cone_min_angle: f32,
    pub cone_max_angle: f32,
    pub cone_increase_per_shot: f32,
    pub cone_decrease_per_second: f32,
    pub cone_decrease_delay_ms: u32,
    pub cone_sneak_multiplier: f32,
    pub recoil_diminish_spring_force: f32,
    pub recoil_diminish_sights_multiplier: f32,
    pub recoil_max_per_shot: f32,
    pub recoil_min_per_shot: f32,
    pub recoil_hip_multiplier: f32,
    pub runaway_recoil_shots: u32,
    pub recoil_arc: f32,
    pub recoil_arc_rotate: f32,
    pub cone_iron_sights_multiplier: f32,
    pub base_stability: f32,
}
