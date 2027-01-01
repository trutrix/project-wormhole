use crate::dev::*;

define_record3! {
    "iden": b"IMAD";
    "name": ImageSpaceAdapter;
    "fields": [
        b"TNAM", TintColor, Vec<[f32;5]>;
        b"BNAM", BlurRadius, Vec<[f32;2]>;
        b"DNAM", Data, RawBytes;
        EditorId;
    ]
}
