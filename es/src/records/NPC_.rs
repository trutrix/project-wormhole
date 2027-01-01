use project_wormhole_proc::define_record3;

use crate::dev::*;

define_record3! {
    "iden": b"NPC_";
    "name": NonPlayerCharacter;
    "fields": [
        EditorId;
        Keyword;
        VirtualMachineAdapter;
        FullName;
        Destructible;
        ObjectBounds;
        PreviewTransform;

        b"ACBS", Config, NpcConfiguration;
        b"AIDT", AiData, NpcAiData;
        b"ANAM", FarAwayModel, FormId;
        b"APPR", AttachParentSlots, Vec<FormId>;
        b"ATKR", AttackRace, FormId;
        b"CNAM", Class, FormId;
        b"CNTO", Item, (FormId, u32);
        b"COCT", ItemCount, u32;
        b"CRIF", CrimeFaction, FormId;
        b"CS2D", Sound, FormId;
        b"CS2E", SoundEndMarker, EmptyParser;
        b"CS2F", SoundFinalize, u8;
        b"CS2H", SoundCount, u32;
        b"CS2K", SoundKeyword, FormId;
        b"CSCR", SoundInherit, FormId;
        b"DATA", DataMarker, EmptyParser;
        b"DNAM", Data, [u16;4];
        b"DOFT", DefaultOutfit, FormId;
        b"DPLT", DefaultPackageList, FormId;
        b"ECOR", CombatOverridePackageList, FormId;
        b"FMIN", FaceMorphIntensity, f32;
        b"FMRI", FaceMorphIndex, u32;
        b"FMRS", FaceMorphValues, [f32;9]; // TODO: make struct
        b"FTST", FaceTexture, FormId;
        b"FTYP", ForcedLocationRefType, FormId;
        b"GWOR", GuardWarning, FormId; // TODO: Unverified
        b"HCLF", HairColor, FormId;
        b"INAM", DeathItem, FormId;
        b"LTPC", LegendaryChance, FormId; // GLOB
        b"LTPT", LegendaryTemplate, FormId;
        b"MRSV", BodyMorphRegionValues, [f32;5]; // TODO: make struct
        b"MSDK", MorphKeys, Vec<u32>;
        b"MSDV", MorphValues, Vec<f32>;
        b"MWGT", Weight, [f32;3];
        b"NAM4", HeightMax, f32;
        b"NAM5", Unknown1, u16;
        b"NAM6", HeightMix, f32;
        b"NAM8", SoundLevel, u32; // TODO: Enum?
        b"NTRM", NativeTerminal, FormId;
        b"OBTE", ObjectCount, u32;
        b"OBTF", ObjectEditorOnly, EmptyParser; // TODO: Always zero, marker?
        b"OBTS", ObjectTemplateItem, ObjectTemplate;
        b"PFRN", PowerArmorStand, FormId; // FURN
        b"PKID", Package, FormId; // PACK
        b"PNAM", HeadParts, FormId;
        b"PRKR", Perk, (FormId, u8); // Perk / level
        b"PRKZ", PerkCount, u32;
        Properties;
        b"QNAM", TextureLight, [f32;4];
        b"RCLR", FollowerElevatorList, FormId; // unverified
        b"RNAM", Race, FormId;
        b"SHRT", ShortName, LocalizedString;
        b"SNAM", Faction, (FormId, u8); // Faction / rank
        b"SOFT", SleepingOutfit, FormId;
        b"SPCT", EffectCount, u32;
        b"SPLO", Effect, FormId;
        b"STCP", AnimationSound, FormId;
        b"STOP", StopMarker, EmptyParser;
        b"TEND", FaceTintData, NpcTintData;
        b"TETI", FaceTintIndex, [u16;2];
        b"TPLT", DefaultTemplate, FormId;
        b"TPTA", TemplateActors, Vec<FormId>;
        b"VTCK", Voice, FormId;
        b"WNAM", Skin, FormId;
        b"ZNAM", CombatStyle, FormId;
    ]
}

#[derive(Debug, NomLE, PartialEq)]
pub struct NpcConfiguration {
    pub flags: u32,
    pub xp_value_offset: i16,
    /// Level, or level multiplier * 1000 if the PC level multiplier flag is set
    pub level: i16,
    pub calc_min_level: u16,
    pub calc_max_level: u16,
    pub disposition_base: i16,
    pub template_flags: u16,
    pub bleedout_override: u16,
    pub unknown: u16,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct NpcAiData {
    pub aggression: u8,
    pub confidence: u8,
    pub energy_level: u8,
    pub responsibility: u8,
    pub mood: u8,
    pub assistance: u8,
    pub aggro_radius_behavior: u8,
    pub unused: u8,
    pub warn: u32,
    pub warn_or_attack: u32,
    pub attack: u32,
    pub no_slow_approach: u32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct NpcTintData {
    pub value: u8,
    pub color: Option<[u8; 4]>,
    pub template_color_index: Option<i16>,
}
