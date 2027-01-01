use crate::dev::*;

define_record3! {
    "iden": b"CMPO";
    "name": Component;
    "fields": [
        EditorId;
        ObjectBounds;
        FullName;
        b"CUSD", CraftSound, FormId;
        b"DATA", AutoCalcValue, u32;
        b"MNAM", ScrapItem, FormId;
        b"GNAM", ModScrapScalar, FormId;
    ]
}
