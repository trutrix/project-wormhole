use crate::dev::*;

// Phases and actions are lists of repeating fields that are not defined yet.
// They are kept as unhandled fields, in order.
define_record3! {
    "iden": b"SCEN";
    "name": Scene;
    "fields": [
        EditorId;
        VirtualMachineAdapter;
        Condition;
        b"FNAM", Flags, RawBytes;
        b"PNAM", ParentQuest, FormId;
    ]
}
