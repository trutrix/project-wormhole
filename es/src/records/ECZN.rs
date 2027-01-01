use crate::dev::*;

define_record3! {
    "iden": b"ECZN";
    "name": EncounterZone;
    "fields": [
        EditorId;
        b"DATA", Data, EncounterZoneData;
    ]
}


#[derive(Debug, NomLE, PartialEq, Eq)]
pub struct EncounterZoneData {
    pub owner: FormId,
    pub location: FormId,
    pub rank: u8,
    pub min_level: u8,
    pub flags: u8,
    pub max_level: u8
}
