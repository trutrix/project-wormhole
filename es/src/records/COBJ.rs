use crate::dev::*;

define_record3! {
    "iden": b"COBJ";
    "name": ConstructibleObject;
    "fields": [
        b"NAM3", Nam3, FormId;
        EditorId;
        Description;
        Condition;
        PickUpPutDown;
        b"CNAM", CreatedObject, FormId;
        b"BNAM", WorkbenchKeyword, FormId;
        b"FVPA", Components, Vec<(FormId, u32)>;
        b"ANAM", MenuArtObject, FormId;
        b"INTV", CreatedObjectCount, ConstructibleObjectCount;
        b"NAM2", Nam2, FormId; // Always 4 bytes - Assuming FormId
        b"NAM1", Nam1, FormId; // Always 4 bytes - Assuming FormId
        b"FNAM", Categories, Vec<FormId>;
        
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct ConstructibleObjectCount {
    pub count: u16,
    pub priority: Option<u16>,
}
