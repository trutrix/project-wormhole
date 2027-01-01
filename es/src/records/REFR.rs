use crate::{dev::*, structs::geometry::LocationRotation};


define_record3! {
    "iden": b"REFR";
    "name": RecordReference;
    "fields": [
        EditorId;
        VirtualMachineAdapter;
        
        b"XOWN", Owner, FormId;
        b"NAME", BaseObject, FormId;
        b"XSCL", Scale, f32;
        b"DATA", LocationRotation, LocationRotation;
        b"XTEL", DoorTeleport, DoorTeleport;
        b"XNDP", DoorPivot, DoorPivot;
        b"XLRT", LocationReferenceType, FormId;
        b"XLKR", LinkedReference, LinkedReference;
        b"XPRM", Primitive, Primitive;
        b"XRFG", ReferenceGroup, FormId;
        b"XLYR", Layer, FormId;
        b"XBSD", Spline, Spline;
        b"XPLK", SplineConnection, FormId;
        b"XRDS", Radius, f32;
        b"XPRD", IdleTime, f32;
        b"XPPA", PatrolMarker, EmptyParser; // Unknown
        b"INAM", Idle, FormId;
        b"PDTO", Unknown1, RawBytes;
        b"XPDD", ProjectedDecal, [f32;2];
        b"XATP", ActivationPoint, RawBytes;
        b"XATR", AttachmentReference, FormId;
        b"XESP", EnableParent, EnableParent;
        b"XRGD", Ragdoll, RawBytes;
        b"XEMI", Emitter, FormId;
        b"XLOC", Lock, RawBytes;
        b"XACT", Action, RawBytes;
        b"XMSP", MaterialSwap, FormId;
        b"ONAM", Open, EmptyParser;
        b"XIS2", IgnoredSandbox, EmptyParser;
        b"XLIG", LightData, RawBytes;
        b"XEZN", EncounterZone, FormId;
        b"XRDO", Radio, RawBytes;
        b"XTRI", CollisionLayer, u32;
        b"XAPD", ActivateParents, RawBytes;
        b"XAPR", ActivateParentsReference, RawBytes;
        b"XLIB", LevelItemBaseObject, FormId;
        b"XWCN", Unknown2, RawBytes;
        b"XWCU", WaterVelocity, RawBytes;
        b"XRNK", OwnerFactionRank, i32;
        b"XLKT", LinkedRefTrans, RawBytes;
        b"XTNM", TeleportLocationName, LocalizedString;
        b"XLCN", PersistantLocation, FormId;
        b"XWPG", PowerGrid1, RawBytes;
        b"XWPN", PowerGrid2, RawBytes;
        b"XLCM", LevelModifier, i32;
        b"XHTW", HeadTrackingWeight, f32;
        b"XFVC", FavorCost, f32;
        b"XALP", Alpha, [u8;2];
        b"XAMC", AmmoCount, u32;
        b"XCNT", ItemCount, i32;
        b"XCVL", Unknown3, RawBytes;
        b"MNAM", PowerComments, ESMString;
        b"XHLT", HealthPercentage, u32;
        b"XMRK", MapMarkerData, EmptyParser; // TODO: Compounded
        b"FNAM", MM1, u8;
        b"FULL", MM2, LocalizedString;
        b"TNAM", MM3, RawBytes;
        b"XSPC", SpawnContainer, FormId;
        b"XOCP", OcculsionPlane, RawBytes;
        b"XCZC", CurrentZoneCell, FormId;
        b"XCZA", Unknown4, RawBytes;
        b"XASP", AcousticRestriction, FormId;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct DoorTeleport {
    pub door: FormId,
    pub location_rotation: LocationRotation,
    pub flags: u32
}

#[derive(Debug, NomLE, PartialEq)]
pub struct DoorPivot {
    pub nav_mesh: FormId,
    pub triangle_index: u16,
    pub padding: u16
}

#[derive(Debug, NomLE, PartialEq)]
pub struct LinkedReference {
    pub refr: FormId,
    // TODO: it has been reported that this field is sometimes only 4 bytes
}


#[derive(Debug, NomLE, PartialEq)]
pub struct Primitive {
    pub bounds: [f32;3], // Divide by 2
    pub color: [f32;3], // Divide by 255
    pub unknown: f32, // Alpha? 
    pub unknown2: u32 // Visibility flags?
}


#[derive(Debug, NomLE, PartialEq)]
pub struct Spline {
    pub slack: f32,
    pub thickness: f32,
    pub extent_x: f32,
    pub extent_y: f32,
    pub extent_z: f32,
    pub wind: u8
}

#[derive(Debug, NomLE, PartialEq)]
pub struct EnableParent {
    pub parent: FormId,
    pub flags: u32,
}
