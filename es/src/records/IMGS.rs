use crate::dev::*;

define_record3! {
    "iden": b"IMGS";
    "name": ImageSpace;
    "fields": [
        b"TX00", LookupTexture, ESMString;
        b"ENAM", Unused, RawBytes;
        b"DNAM", DepthOfField, RawBytes;
        b"TNAM", Tint, [f32;4];
        b"CNAM", Cinematic, [f32;3];
        b"HNAM", Hdr, [f32;9];
        EditorId;
    ]
}
