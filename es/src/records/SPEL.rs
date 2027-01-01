use crate::dev::*;

define_record3! {
    "iden": b"SPEL";
    "name": Spell;
    "fields": [
        EditorId;
        ObjectBounds;
        FullName;
        Keyword;
        Description;
        Condition;
        b"ETYP", EquipmentType, FormId;
        b"SPIT", Data, SpellData;
        b"EFID", EffectId, FormId;
        b"EFIT", EffectData, EffectItemData;
    ]
}



/// Size 36 bytes
#[derive(Debug, NomLE, PartialEq)]
pub struct SpellData {
    pub base_cost: u32,
    pub flags: u32,
    pub type_: u32,
    pub charge_time: f32,
    pub cast_type: u32,
    pub target_type: u32,
    pub cast_duration: f32,
    pub range: f32,
    pub casting_perk: FormId,
}
