use crate::dev::*;

define_record3! {
    "iden": b"REVB";
    "name": Reverb;
    "fields": [
        EditorId;
        b"DATA", Data, ReverbData;
        b"ANAM", Class, u32; // TODO: enum?;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct ReverbData {
    pub decay_time: u16,
    pub hf_reference: u16,
    pub room_filter: i8,
    pub room_hf_filter: i8,
    pub reflections: i8,
    pub reverb_amp: i8,
    /// Stored multiplied by 100
    pub decay_hf_ratio: u8,
    pub reflect_delay: u8,
    pub reverb_delay: u8,
    pub diffusion: u8,
    pub density: u8,
    pub unknown: u8,
}
