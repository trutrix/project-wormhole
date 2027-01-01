use crate::dev::*;

define_record3! {
    "iden": b"CLMT";
    "name": Climate;
    "fields": [
        EditorId;
        ModelData;
        b"WLST", WeatherList, Vec<WeatherData>;
        b"FNAM", SunTexture, ESMString;
        b"GNAM", SunGlareTexture, ESMString;
        b"TNAM", SunTiming, ClimateTiming;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct WeatherData {
    pub weather_id: FormId,
    pub chance: u32,
    pub global_id: FormId
}

#[derive(Debug, NomLE, PartialEq)]
pub struct ClimateTiming {
    /// Times are in units of 10 minutes
    pub sunrise_begin: u8,
    pub sunrise_end: u8,
    pub sunset_begin: u8,
    pub sunset_end: u8,
    pub volatility: u8,
    pub moons: u8,
}
