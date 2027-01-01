use crate::dev::*;

define_record3! {
    "iden": b"OMOD";
    "name": ObjectModification;
    "fields": [
        EditorId;
        FullName;
        Description;
        ModelData;
        b"DATA", Data, ObjectModificationData;
        b"NAM1", Priority, u8;
        b"FNAM", FilterKeywords, Vec<FormId>;
        b"FLTR", Filter, ESMString;
        b"LNAM", LooseMod, FormId;
        b"MNAM", TargetOMODKeywords, Vec<FormId>;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct ObjectModificationData {
    pub include_count: u32,
    pub property_count: u32,
    pub unknown1: u8,
    pub unknown2: u8,
    /// The record type this applies to, such as `WEAP`
    pub form_type: FourCC,
    pub max_rank: u8,
    pub level_tier_scaled_offset: u8,
    pub attach_point: FormId,
    #[nom(LengthCount = "le_u32")]
    pub attach_parent_slots: Vec<FormId>,
    #[nom(LengthCount = "le_u32")]
    pub items: Vec<[u32; 2]>,
    #[nom(Count = "include_count")]
    pub includes: Vec<ObjectModInclude>,
    #[nom(Count = "property_count")]
    pub properties: Vec<ObjectModProperty>,
}
