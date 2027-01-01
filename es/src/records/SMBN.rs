use crate::dev::*;

define_record3! {
    "iden": b"SMBN";
    "name": StoryManagerBranchNode;
    "fields": [
        b"CITC", ConditionCount, u32;
        EditorId;
        Condition;
        b"SNAM", PreviousSibling, FormId;
        b"PNAM", ParentNode, FormId;
        b"XNAM", MaxConcurrentQuests, u32;
        b"DNAM", Flags, StoryManagerBranchNodeFlags;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct StoryManagerBranchNodeFlags {
    pub node_flags: u16,
    pub quest_flags: u16,
}
