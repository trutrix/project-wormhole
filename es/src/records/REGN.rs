use crate::dev::*;

define_record3! {
    "iden": b"REGN";
    "name": Region;
    "fields": [
        b"RDMP", MapName, LocalizedString;
        EditorId;
        b"RCLR", Color, Color4;
        b"WNAM", WorldSpace, FormId;
        b"RPLD", PointList, Vec<[f32;2]>;
        b"RDOT", DataObject, EmptyParser; // Appears to be zero-length, maybe a marker?
        b"RDAT", DataHeader, [u16;4]; // TODO: 4 values
        b"RDMO", DataMod, FormId;
        b"RDSA", Sounds, Vec<RegionSound>;
        b"ANAM", OcculsionAccuracy, f32;
        b"RPLI", EdgeFalloff, u32;
        b"RDGS", Unknown1, EmptyParser; // TODO: zero-length
        b"RDWT", WeatherTypes, Vec<RegionWeather>;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct RegionSound {
    pub sound: FormId,
    pub flags: u32,
    pub chance: f32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct RegionWeather {
    pub weather: FormId,
    pub chance: u32,
    pub global: FormId,
}
