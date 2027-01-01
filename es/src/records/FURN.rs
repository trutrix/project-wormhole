use crate::dev::*;

// This has an empty stop record, implying special parsing is needed.


define_record3! {
    "iden": b"FURN";
    "name": Furniture;
    "fields": [
        b"COCT", ItemCount, u32;
        EditorId;
        Keyword;
        ModelData;
        Destructible;
        ObjectBounds;
        VirtualMachineAdapter;
        FullName;
        PreviewTransform;
        Condition;
        b"CITC", ConditionCount, u32;

        Properties;
        b"NTRM", NativeTerminal, FormId;
        b"STOP", StopMark, EmptyParser; // Marker for end of object template
        b"ENAM", MarkerIndex, u32;
        b"WBDT", WorkbenchData, Vec<u8>; // One or two bytes
        b"NAM0", Unknown1, u32; // Always 4 bytes
        b"MNAM", ActiveMarker, (u16, u16); // Always 4 bytes - 2 values - TODO: validate
        b"FNAM", Flags, u16; // TODO: bitfield
        b"SNAM", MarkerParameters, RawBytes;
        b"CNTO", Unknown2, (FormId, u32);
        b"PNAM", Unknown3, Color4;
        b"NAM1", Unknown4, u32;
        b"ATTX", ActivateTextOverride, LocalizedString;
        b"XMRK", MarkerModel, ESMString;
        b"NVNM", Navmesh, RawBytes;
        b"FNPR", MarkerEntryPoint, [u8;4];
        b"OBTS", ObjectModTemplate, ObjectTemplate;
        b"OBTE", ObjectModCount, u32;
        b"FTYP", ForcedLocationRefType, FormId;
        b"APPR", AttachParentRef, Vec<FormId>;
    ]
}
