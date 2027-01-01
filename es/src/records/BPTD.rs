use crate::dev::*;

define_record3! {
    "iden": b"BPTD";
    "name": BodyPartData;
    "fields": [
        b"JNAM", OnCrippleDebris, FormId;
        b"INAM", OnCrippleBloodImpact, FormId;
        b"CNAM", OnCrippleImpactDataSet, FormId;
        b"BNAM", OnCrippleArtObject, FormId;
        EditorId;
        ModelData;

        // Compound data list
        b"BPTN", BodyPartName, LocalizedString;
        b"BPNN", BodyPartNode, ESMString;
        b"BPNT", BodyPartVats, ESMString;
        b"BPND", BodyPartDestruction, RawBytes;
        b"NAM1", LimbReplacementModel, ESMString;
        b"NAM4", GoreTargetBone, ESMString;
        b"NAM5", ModelInfo, RawBytes;
        b"ENAM", HitReactionStart, ESMString;
        b"FNAM", HitReactionEnd, ESMString;
        b"DNAM", TwistVariablePrefix, ESMString;
    ]
}
