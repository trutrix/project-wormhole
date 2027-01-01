use crate::dev::*;

define_record3! {
    "iden": b"PACK";
    "name": Package;
    "fields": [
        b"PTDA", Target, PackageTarget;
        b"PKCU", Counter, PackageCounter;
        b"PSDT", Schedule, PackageSchedule;
        b"PKDT", Data, PackageData;
        b"XNAM", Marker, u8;
        b"UNAM", InputIndex, i8;
        b"QNAM", OwnerQuest, FormId;
        b"PRCB", RootProcedure, (u32,u32);
        b"PNAM", BranchName, ESMString;
        b"PKC2", DataInputIndex, u8;
        b"PFO2", FlagsOverride, RawBytes;
        b"PDTO", TopicData, RawBytes;
        b"INAM", Idle, FormId;
        b"IDLT", IdleTimer, f32;
        b"IDLF", IdleFlags, u8;
        b"IDLC", IdleAnimationCount, u8;
        b"IDLA", IdleAnimations, Vec<FormId>;
        b"FNAM", ProcedureFlags, u32;
        b"CNAM", InputValue, RawBytes;
        b"BNAM", ProcedureName, ESMString;
        b"ANAM", ProcedureType, ESMString;
        b"CITC", ConditionCount, u32;
        EditorId;
        VirtualMachineAdapter;
        Condition;
        b"PLDT", Location, PackageLocation;
        b"POBA", OnBeginMarker, EmptyParser;
        b"POEA", OnEndMarker, EmptyParser;
        b"POCA", OnChangeMarker, EmptyParser;
        
    ]
}



#[derive(Debug, NomLE, PartialEq)]
pub struct PackageData {
    pub flags: u32,
    pub type_: u8,
    pub interrupt_override: u8,
    pub preferred_speed: u8,
    pub unused: u8,
    pub interrupt_flags: u16,
    pub unused2: u16,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct PackageSchedule {
    pub month: i8,
    pub day_of_week: i8,
    pub date: u8,
    pub hour: i8,
    pub minute: i8,
    pub unused: [u8; 3],
    pub duration_minutes: u32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct PackageCounter {
    pub data_input_count: u32,
    pub template: FormId,
    pub version: u32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct PackageTarget {
    pub type_: i32,
    /// Meaning depends on `type_`
    pub value: u32,
    pub count: i32,
}
