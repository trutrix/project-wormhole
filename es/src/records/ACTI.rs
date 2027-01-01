use crate::dev::*;

define_record3! {
    "iden": b"ACTI";
    "name": Activator;
    "fields": [
        b"CITC", ConditionCount, u32;
        EditorId;
        ModelData;
        ObjectBounds;
        PreviewTransform;
        Condition;
        VirtualMachineAdapter;
        Destructible;
        FullName;
        Keyword;
        Properties;
        ActivateTextOverride;
        b"NTRM", NativeTerminal, [b"TERM"];
        b"SNAM", SoundLooping, [b"SOUN"];
        
        // Compound destruction fields
        b"DAMC", DamageResistance, Vec<(FormId, u32)>;
        b"FNAM", Flags, u16;
        b"FTYP", ForcedLocRefType, FormId;
        b"PNAM", MarkerColor, Color4;
        b"RADR", RadioReciever, RadioReceiver;
        b"STCP", AnimationSound, FormId;
        b"VNAM", SoundActivation, FormId;
        b"WNAM", WaterType, FormId;
    ];
    "flags": [
        // Flags - these are just guesses
        0x00000002, NeverFades;
        0x00000004, NonOccluder;
        0x00000040, HeadingMarker;
        0x00000080, MustUpdateAnims;
        0x00000100, HiddenFromLocalMap;
        0x00000200, HeadtrackMarker;
        0x00000400, UsedAsPlatform;
        0x00001000, HasDistantLOD;
        0x00002000, RandomAnimStart;
        0x00004000, Dangerous;
        0x00020000, IgnoreObjectInteraction;
        0x00080000, IsMarker;
        0x00200000, Obstacle;
        0x00400000, NavmeshFilter;
        0x00800000, NavmeshBoundingBox;
        0x02000000, ChildCanUse;
        0x04000000, NavmeshGround;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct RadioReceiver {
    pub sound_model: FormId,
    pub frequency: f32,
    pub volume: f32,
    pub starts_active: u8,
    pub no_signal_static: Option<u8>,
}
