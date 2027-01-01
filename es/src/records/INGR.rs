use crate::dev::*;

// Only one record for this in all of FO4
// Probably for crafting is TES


define_record3! {
    "iden": b"INGR";
    "name": Ingredient;
    "fields": [
        EditorId;
        ModelData;
        ObjectBounds;
        FullName;
        PickUpPutDown;
        b"EFID", BaseEffect, FormId;
        b"ENIT", EffectData, IngredientEffectData;
        b"EFIT", EffectRadius, EffectItemData;
        b"DATA", Data, (FormId, f32);
        // TODO: find the rest of the fields
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct IngredientEffectData {
    pub value: i32,
    pub flags: u32,
}
