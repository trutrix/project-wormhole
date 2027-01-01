use crate::dev::*;

define_record3! {
    "iden": b"IDLE";
    "name": IdleAnimation;
    "fields": [
        EditorId;
        Condition;
        b"DATA", Data, IdleData;
        b"ENAM", AnimEvent, ESMString; // TODO: verify type
        b"GNAM", AnimFile, ESMString;
        b"DNAM", BehaviorGraph, ESMString;
        b"ANAM", RelatedAnims, (FormId, FormId);
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct IdleData {
    pub looping_seconds_min: u8,
    pub looping_seconds_max: u8,
    pub flags: u8,
    pub animation_group_section: u8,
    pub replay_delay: u16,
}
