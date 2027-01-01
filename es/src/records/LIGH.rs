use crate::dev::*;

define_record3! {
    "iden": b"LIGH";
    "name": Light;
    "fields": [
        EditorId;
        ObjectBounds;
        PreviewTransform;
        VirtualMachineAdapter;
        ModelData;
        Keyword;
        Destructible;
        FullName;
        Properties;
        b"DATA", Data, LightData;
        b"FNAM", FadeValue, f32;
        b"NAM0", Gobo, ESMString;
        b"WGDR", GodRays, FormId;
        b"LNAM", Lens, FormId;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct LightData {
    pub time: i32,
    pub radius: u32,
    pub color: Color4,
    pub flags: u32,
    pub falloff_exponent: f32,
    pub fov: f32,
    pub near_clip: f32,
    pub flicker_period: f32,
    pub flicker_intensity_amplitude: f32,
    pub flicker_movement_amplitude: f32,
    /// What follows differs between form versions: 8, 20 and 24 bytes are used in Fallout4.esm
    pub rest: RawBytes
}
