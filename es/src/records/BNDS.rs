use crate::dev::*;

define_record3! {
    "iden": b"BNDS";
    "name": BendableSpline;
    "fields": [
        EditorId;
        ObjectBounds;
        b"DNAM", Data, BendableSplineData;
        b"TNAM", Texture, FormId;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct BendableSplineData {
    pub default_tiles: f32,
    pub default_slices: u16,
    pub tiles_relative_to_length: u16,
    pub default_color: [f32; 3],
    pub wind_sensibility: f32,
    pub wind_flexibility: f32,
}
