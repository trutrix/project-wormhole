use crate::dev::*;


// Contains refs

define_record3! {
    "iden": b"ASPC";
    "name": AcousticSpace;
    "fields": [
        b"SNAM", AmbientSound, FormId;
        EditorId;
        ObjectBounds;
        b"WNAM", WeatherAttenuation, u16;
        b"XTRI", IsInterior, u8; // TODO: Find correct type
        b"RDAT", UseSoundFromRegion, FormId; // Ref
        b"SMAM", LoopingSound, FormId; // Ref
        b"BNAM", EnviromentType, FormId;
    ]
}

// Field dump - {OBND, XTRI, WNAM, RDAT, BNAM, SNAM}
