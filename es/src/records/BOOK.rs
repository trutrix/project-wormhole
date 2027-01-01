use crate::dev::*;

define_record3! {
    "iden": b"BOOK";
    "name": Book;
    "fields": [
        EditorId;
        ObjectBounds;
        PreviewTransform;
        ModelData;
        Keyword;
        VirtualMachineAdapter;
        FullName;
        Description;
        PickUpPutDown;
        b"CNAM", Description2, ESMString;
        b"INAM", InventoryArt, FormId;
        b"FIMD", FeaturedItemMessage, LocalizedString;
        b"DNAM", BookData, BookData;
        b"DATA", BookData2, ValueWeight;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct BookData {
    pub flags: u8,
    /// Perk, spell or actor value, depending on `flags`
    pub teaches: FormId,
    pub text_offset_x: u32,
    pub text_offset_y: u32,
}
