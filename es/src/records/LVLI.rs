use crate::dev::*;

define_record3! {
    "iden": b"LVLI";
    "name": LeveledItem;
    "fields": [
        EditorId;
        ObjectBounds;
        b"COED", ExtraData, LeveledEntryOwner;
        b"LVLM", MaxCount, u8;
        b"LVLD", ChanceNone, u8;
        b"LVLF", Flags, u8;
        b"LLCT", Count, u8;

        b"ONAM", OverrideName, LocalizedString;

        b"LVSG", EpicLootChance, FormId; // GLOB
        b"LVLO", BaseData, LeveledEntry;
        b"LLKC", KeywordChances, Vec<(FormId, u32)>; // TODO: verify
        b"LVLG", UseGlobal, FormId;
    ]
}
