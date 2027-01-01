use crate::dev::*;

define_record3! {
    "iden": b"PROJ";
    "name": Projectile;
    "fields": [
        EditorId;
        ObjectBounds;
        FullName;
        ModelData;
        Destructible;
        b"DNAM", Data, ProjectileData;
        b"VNAM", SoundLevel, u32; // TODO: enum?
        b"DATA", EmptyData, EmptyParser; // Always zero, maybe a marker
        b"NAM1", SubModelFilePath, ESMString;
        b"NAM2", SubModelInfo, ModelTexture;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct ProjectileData {
    pub flags: u16,
    pub type_: u16,
    pub gravity: f32,
    pub speed: f32,
    pub range: f32,
    pub light: FormId,
    pub muzzle_flash_light: FormId,
    pub explosion_proximity: f32,
    pub explosion_timer: f32,
    pub explosion: FormId,
    pub sound: FormId,
    pub muzzle_flash_duration: f32,
    pub fade_duration: f32,
    pub impact_force: f32,
    pub countdown_sound: FormId,
    pub disable_sound: FormId,
    pub default_weapon_source: FormId,
    pub cone_spread: f32,
    pub collision_radius: f32,
    pub lifetime: f32,
    pub relaunch_interval: f32,
    pub decal_data: FormId,
    pub collision_layer: FormId,
    pub tracer_frequency: u8,
    pub vats_projectile: FormId,
}
