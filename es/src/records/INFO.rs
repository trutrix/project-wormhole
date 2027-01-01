use crate::dev::*;

define_record3! {
    "iden": b"INFO";
    "name": DialogResponse;
    "fields": [
        EditorId;
        VirtualMachineAdapter;
        Condition;
        b"ENAM", Flags, RawBytes;
        b"PNAM", PreviousInfo, FormId;
        b"TRDA", ResponseData, RawBytes; // TODO: struct
        b"NAM1", ResponseText, LocalizedString;
        b"NAM2", ScriptNotes, ESMString;
        b"NAM3", Edits, ESMString;
        b"ANAM", Speaker, FormId;
        b"RNAM", Prompt, LocalizedString;
    ]
}
