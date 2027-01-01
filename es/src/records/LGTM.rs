use crate::dev::*;

define_record3! {
    "iden": b"LGTM";
    "name": LightingTemplate;
    "fields": [
        EditorId;
        b"DALC", DirectionalAmbientLightingColor, DirectionalAmbientLighting;
        b"DATA", Data, LightingTemplateData;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct LightingTemplateData(pub RawBytes);
