use crate::{dev::*, structs::geometry::ObjectBounds};

define_record3! {
    "iden": b"AMMO";
    "name": Ammo;
    "fields": [
        EditorId;
        ObjectBounds;
        ModelData;
        PreviewTransform;
        
        FullName;
        Description;
        PickUpPutDown;
        Keyword;

        b"DATA", Data, (u32, f32); // Unknown struct
        b"DNAM", Damage, AmmoData;
        b"ONAM", ShortName, LocalizedString;
        b"NAM1", CasingModel, ESMString;
        b"NAM2", ModelInfo, ModelTexture;
        
    ]
}


// Field dump - {MODT, ZNAM, DESC, NAM1, MODL, KWDA, NAM2, OBND, PTRN, FULL, YNAM, ONAM, KSIZ, DATA}

#[derive(Debug, NomLE, PartialEq)]
pub struct AmmoData {
    pub projectile: FormId,
    pub flags: u8,
    pub unused: [u8; 3],
    pub damage: f32,
    pub health: u32,
}
