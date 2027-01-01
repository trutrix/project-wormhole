use crate::dev::*;

define_record3! {
    "iden": b"AORU";
    "name": AttractionRule;
    "fields": [
        EditorId;
        b"AOR2", AttractionRuleData, AttractionRuleData;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct AttractionRuleData {
    pub radius: f32,
    pub min_delay: f32,
    pub max_delay: f32,
    pub requires_line_of_sight: u8,
    pub combat_target: u8,
    pub unused: [u8; 2],
}
