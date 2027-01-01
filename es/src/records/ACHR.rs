use crate::dev::*;


define_record3! {
    "iden": b"ACHR";
    "name": ActorReference;
    "fields": [
        b"XSCL", Scale, f32;
        b"DATA", LocationRotation, LocationRotation;
        b"NAME", BaseObject, FormId;
        EditorId;
    ]
}
