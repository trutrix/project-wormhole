use crate::{dev::*, structs::geometry::ObjectBounds};


// Also known as ingestible

define_record3! {
    "iden": b"ALCH";
    "name": Alchemy;
    "fields": [
        EditorId;
        ObjectBounds;
        PreviewTransform;
        FullName;
        Description;
        Condition;
        ModelData;
        Keyword;
        PickUpPutDown;
        b"CUSD", CustomData, FormId;
        b"DATA", Data, f32;
        b"ENIT", EffectData, AlchemyEffectData;
        b"DNAM", Dynamic, LocalizedString;
        b"EFID", Effect, FormId;
        b"EFIT", EffectData2, EffectItemData;
        b"DEST", DecalData, DestructibleHeader;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct AlchemyEffectData {
    pub value: i32,
    pub flags: u32,
    pub addiction: FormId,
    pub addiction_chance: f32,
    pub consume_sound: FormId,
}
