use crate::dev::*;


define_record3! {
    "iden": b"NAVM"; 
    "name": NavigationMesh;
    "fields": [
        b"NVNM", NavigationMeshData, RawBytes;
        EditorId;
    ]
}
