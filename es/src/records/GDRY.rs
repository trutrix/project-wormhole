use crate::dev::*;

define_record3! {
    "iden": b"GDRY";
    "name": Godray;
    "fields": [
        EditorId;
        b"DATA", Data, GodrayData;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct GodrayData(pub RawBytes);
