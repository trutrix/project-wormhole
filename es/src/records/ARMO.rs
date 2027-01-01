use crate::dev::*;

define_record3! {
    "iden": b"ARMO";
    "name": Armor;
    "fields": [
        EditorId;
        ObjectBounds;
        ModelData;
        PreviewTransform;
        Description;

        b"KSIZ", KeywordCount, u32;
        b"KWDA", Keywords, Vec<FormId>; // Refs

        b"MOD2", ModelPath2, ModelPath;
        b"MOD3", ModelPath3, ModelPath;
        b"MOD4", ModelPath4, ModelPath;
        b"MOD5", ModelPath5, ModelPath;

        b"MO2T", ModelTexture2, ModelTexture;
        b"MO3T", ModelTexture3, ModelTexture;
        b"MO4T", ModelTexture4, ModelTexture;
        b"MO5T", ModelTexture5, ModelTexture;

        b"MO2F", ModelFlags2, ModelFlags;
        b"MO3F", ModelFlags3, ModelFlags;
        b"MO4F", ModelFlags4, ModelFlags;
        b"MO5F", ModelFlags5, ModelFlags;

        b"MO2S", ModelMaterialSwap2, ModelMaterialSwap;
        b"MO3S", ModelMaterialSwap3, ModelMaterialSwap;
        b"MO4S", ModelMaterialSwap4, ModelMaterialSwap;
        b"MO5S", ModelMaterialSwap5, ModelMaterialSwap;

        VirtualMachineAdapter;
        PickUpPutDown;

        b"DATA", Data, ArmorData;
        b"FNAM", Data2, ArmorRating;

        b"DAMA", DamageResistances, Vec<(FormId, u32)>;
        b"TNAM", TemplateArmor, FormId; // Ref
        b"INRD", InstancedNaming, FormId;

        b"EITM", ObjectEffect, FormId;
        b"INDX", Unknown2, u16;
        
        b"STOP", Unknown3, EmptyParser;
        b"OBTS", ObjectTemplate, ObjectTemplate;
        b"APPR", AttachParentSlots, Vec<FormId>;
        b"BAMT", AlternateBlockMaterial, FormId;
        b"OBTE", ObjectTemplateExtra, u32;
        b"OBTF", ObjectTemplateFlags, EmptyParser;

        FullName;
        b"ETYP", EquipmentType, FormId;
        b"BOD2", BipedBodyTemplate, u32;
        b"RNAM", Race, FormId; // Ref
    ]
}

// Field dump - {ETYP, EITM, APPR, MO2S, ZNAM, BAMT, OBTS, MO2T, OBTF, RNAM, MO4S, FNAM, DATA, FULL, BOD2, INDX, VMAD, MOD2, MODL, KWDA, OBTE, KSIZ, OBND, MOD4, PTRN, DAMA, DESC, YNAM, STOP, MO4T, INRD}

#[derive(Debug, NomLE, PartialEq)]
pub struct ArmorData {
    pub value: i32,
    pub weight: f32,
    pub health: u32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct ArmorRating {
    pub armor_rating: u16,
    pub base_addon_index: u16,
    pub stagger_rating: u8,
    pub unused: [u8; 3],
}
