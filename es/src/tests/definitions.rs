//! Compares the field definitions with the field sizes found in the real Fallout4.esm.

use std::collections::BTreeMap;

use crate::{dev::*, records::all::*};

/// Parse one field of a record through its definition. Returns how many bytes it did not use.
fn unused_bytes(record: &FourCC, field: &FourCC, data: &[u8]) -> Option<Result<usize, ()>> {
    macro_rules! leftover { ($e:expr) => { $e.map(|r| r.map(|(rest, _)| rest.len()).map_err(|_| ())) } }
    match &record.0 {
        b"AACT" => leftover!(ActionField::parse_data(field, data)),
        b"ACHR" => leftover!(ActorReferenceField::parse_data(field, data)),
        b"ACTI" => leftover!(ActivatorField::parse_data(field, data)),
        b"ADDN" => leftover!(AddonNodeField::parse_data(field, data)),
        b"AECH" => leftover!(AudioEffectChainField::parse_data(field, data)),
        b"ALCH" => leftover!(AlchemyField::parse_data(field, data)),
        b"AMDL" => leftover!(AimModelField::parse_data(field, data)),
        b"AMMO" => leftover!(AmmoField::parse_data(field, data)),
        b"ANIO" => leftover!(AnimatedObjectField::parse_data(field, data)),
        b"AORU" => leftover!(AttractionRuleField::parse_data(field, data)),
        b"ARMA" => leftover!(ArmorAddonField::parse_data(field, data)),
        b"ARMO" => leftover!(ArmorField::parse_data(field, data)),
        b"ARTO" => leftover!(ArtObjectField::parse_data(field, data)),
        b"ASPC" => leftover!(AcousticSpaceField::parse_data(field, data)),
        b"ASTP" => leftover!(AssociationTypeField::parse_data(field, data)),
        b"AVIF" => leftover!(ActorValueInformationField::parse_data(field, data)),
        b"BNDS" => leftover!(BendableSplineField::parse_data(field, data)),
        b"BOOK" => leftover!(BookField::parse_data(field, data)),
        b"BPTD" => leftover!(BodyPartDataField::parse_data(field, data)),
        b"CAMS" => leftover!(CameraShotField::parse_data(field, data)),
        b"CELL" => leftover!(CellField::parse_data(field, data)),
        b"CLAS" => leftover!(ClassField::parse_data(field, data)),
        b"CLFM" => leftover!(ColorField::parse_data(field, data)),
        b"CLMT" => leftover!(ClimateField::parse_data(field, data)),
        b"CMPO" => leftover!(ComponentField::parse_data(field, data)),
        b"COBJ" => leftover!(ConstructibleObjectField::parse_data(field, data)),
        b"COLL" => leftover!(CollisionLayerField::parse_data(field, data)),
        b"CONT" => leftover!(ContainerField::parse_data(field, data)),
        b"CPTH" => leftover!(CameraPathField::parse_data(field, data)),
        b"CSTY" => leftover!(CombatStyleField::parse_data(field, data)),
        b"DEBR" => leftover!(DebrisField::parse_data(field, data)),
        b"DFOB" => leftover!(DefaultObjectField::parse_data(field, data)),
        b"DIAL" => leftover!(DialogField::parse_data(field, data)),
        b"DLBR" => leftover!(DialogBranchField::parse_data(field, data)),
        b"DLVW" => leftover!(DialogViewField::parse_data(field, data)),
        b"DMGT" => leftover!(DamageTypeField::parse_data(field, data)),
        b"DOBJ" => leftover!(DefaultObjectsField::parse_data(field, data)),
        b"DOOR" => leftover!(DoorField::parse_data(field, data)),
        b"ECZN" => leftover!(EncounterZoneField::parse_data(field, data)),
        b"EFSH" => leftover!(EffectShaderField::parse_data(field, data)),
        b"ENCH" => leftover!(ObjectEffectField::parse_data(field, data)),
        b"EQUP" => leftover!(EquipTypeField::parse_data(field, data)),
        b"EXPL" => leftover!(ExplosionField::parse_data(field, data)),
        b"FACT" => leftover!(FactionField::parse_data(field, data)),
        b"FLOR" => leftover!(FloraField::parse_data(field, data)),
        b"FLST" => leftover!(FormIdListField::parse_data(field, data)),
        b"FSTP" => leftover!(FootstepField::parse_data(field, data)),
        b"FSTS" => leftover!(FootstepSetField::parse_data(field, data)),
        b"FURN" => leftover!(FurnitureField::parse_data(field, data)),
        b"GDRY" => leftover!(GodrayField::parse_data(field, data)),
        b"GLOB" => leftover!(GlobalField::parse_data(field, data)),
        b"GMST" => leftover!(GameSettingField::parse_data(field, data)),
        b"GRAS" => leftover!(GrassField::parse_data(field, data)),
        b"HAZD" => leftover!(HazardField::parse_data(field, data)),
        b"HDPT" => leftover!(HeadPartField::parse_data(field, data)),
        b"IDLE" => leftover!(IdleAnimationField::parse_data(field, data)),
        b"IDLM" => leftover!(IdleMarkerField::parse_data(field, data)),
        b"IMAD" => leftover!(ImageSpaceAdapterField::parse_data(field, data)),
        b"IMGS" => leftover!(ImageSpaceField::parse_data(field, data)),
        b"INGR" => leftover!(IngredientField::parse_data(field, data)),
        b"INNR" => leftover!(InstanceNamingRulesField::parse_data(field, data)),
        b"IPCT" => leftover!(ImpactField::parse_data(field, data)),
        b"IPDS" => leftover!(ImpactDataSetField::parse_data(field, data)),
        b"KEYM" => leftover!(KeyField::parse_data(field, data)),
        b"KSSM" => leftover!(KeywordSoundMappingField::parse_data(field, data)),
        b"KYWD" => leftover!(KeywordField::parse_data(field, data)),
        b"LAND" => leftover!(LandscapeField::parse_data(field, data)),
        b"LAYR" => leftover!(LayerField::parse_data(field, data)),
        b"LCRT" => leftover!(LocationReferenceTypeField::parse_data(field, data)),
        b"LCTN" => leftover!(LocationField::parse_data(field, data)),
        b"LENS" => leftover!(LensFlareField::parse_data(field, data)),
        b"LGTM" => leftover!(LightingTemplateField::parse_data(field, data)),
        b"LIGH" => leftover!(LightField::parse_data(field, data)),
        b"LSCR" => leftover!(LoadingScreenField::parse_data(field, data)),
        b"LTEX" => leftover!(LandscapeTextureField::parse_data(field, data)),
        b"LVLI" => leftover!(LeveledItemField::parse_data(field, data)),
        b"LVLN" => leftover!(LeveledNPCField::parse_data(field, data)),
        b"MATO" => leftover!(MaterialObjectField::parse_data(field, data)),
        b"MATT" => leftover!(MaterialTypeField::parse_data(field, data)),
        b"MESG" => leftover!(MessageField::parse_data(field, data)),
        b"MGEF" => leftover!(MagicEffectField::parse_data(field, data)),
        b"MISC" => leftover!(MiscItemField::parse_data(field, data)),
        b"MOVT" => leftover!(MovementTypeField::parse_data(field, data)),
        b"MSTT" => leftover!(MoveableStaticField::parse_data(field, data)),
        b"MSWP" => leftover!(MaterialSwapField::parse_data(field, data)),
        b"MUSC" => leftover!(MusicTypeField::parse_data(field, data)),
        b"MUST" => leftover!(MusicTrackField::parse_data(field, data)),
        b"NAVI" => leftover!(NavigationMeshInfoMapField::parse_data(field, data)),
        b"NAVM" => leftover!(NavigationMeshField::parse_data(field, data)),
        b"NOCM" => leftover!(NavObstacleManagerField::parse_data(field, data)),
        b"NOTE" => leftover!(NoteField::parse_data(field, data)),
        b"NPC_" => leftover!(NonPlayerCharacterField::parse_data(field, data)),
        b"OMOD" => leftover!(ObjectModificationField::parse_data(field, data)),
        b"OTFT" => leftover!(OutfitField::parse_data(field, data)),
        b"OVIS" => leftover!(ObjectVisibilityField::parse_data(field, data)),
        b"PACK" => leftover!(PackageField::parse_data(field, data)),
        b"PERK" => leftover!(PerkField::parse_data(field, data)),
        b"PGRE" => leftover!(PlacedGrenadeField::parse_data(field, data)),
        b"PHZD" => leftover!(PlayerHazardField::parse_data(field, data)),
        b"PKIN" => leftover!(PackInField::parse_data(field, data)),
        b"PMIS" => leftover!(PlacedMissleField::parse_data(field, data)),
        b"PROJ" => leftover!(ProjectileField::parse_data(field, data)),
        b"QUST" => leftover!(QuestField::parse_data(field, data)),
        b"RACE" => leftover!(RaceField::parse_data(field, data)),
        b"REFR" => leftover!(RecordReferenceField::parse_data(field, data)),
        b"REGN" => leftover!(RegionField::parse_data(field, data)),
        b"RELA" => leftover!(RelationshipField::parse_data(field, data)),
        b"REVB" => leftover!(ReverbField::parse_data(field, data)),
        b"RFCT" => leftover!(VisualEffectField::parse_data(field, data)),
        b"RFGP" => leftover!(ReferenceGroupField::parse_data(field, data)),
        b"SCCO" => leftover!(SceneCollectionField::parse_data(field, data)),
        b"SCOL" => leftover!(StaticCollectionField::parse_data(field, data)),
        b"SCSN" => leftover!(AudioCategorySnapshotField::parse_data(field, data)),
        b"SMBN" => leftover!(StoryManagerBranchNodeField::parse_data(field, data)),
        b"SMEN" => leftover!(StoryManagerEventNodeField::parse_data(field, data)),
        b"SMQN" => leftover!(StoryManagerQuestNodeField::parse_data(field, data)),
        b"SNCT" => leftover!(SoundCategoryField::parse_data(field, data)),
        b"SNDR" => leftover!(SoundDescriptorField::parse_data(field, data)),
        b"SOPM" => leftover!(SoundOutputModelField::parse_data(field, data)),
        b"SOUN" => leftover!(SoundMarkerField::parse_data(field, data)),
        b"SPEL" => leftover!(SpellField::parse_data(field, data)),
        b"SPGD" => leftover!(ShaderParticleGeometryField::parse_data(field, data)),
        b"STAG" => leftover!(SoundTagField::parse_data(field, data)),
        b"STAT" => leftover!(StaticField::parse_data(field, data)),
        b"TACT" => leftover!(TalkingActivatorField::parse_data(field, data)),
        b"TERM" => leftover!(TerminalField::parse_data(field, data)),
        b"TES4" => leftover!(FileHeaderField::parse_data(field, data)),
        b"TREE" => leftover!(TreeField::parse_data(field, data)),
        b"TRNS" => leftover!(TransformField::parse_data(field, data)),
        b"TXST" => leftover!(TextureSetField::parse_data(field, data)),
        b"VTYP" => leftover!(VoiceTypeField::parse_data(field, data)),
        b"WATR" => leftover!(WaterField::parse_data(field, data)),
        b"WEAP" => leftover!(WeaponField::parse_data(field, data)),
        b"WRLD" => leftover!(WorldspaceField::parse_data(field, data)),
        b"WTHR" => leftover!(WeatherField::parse_data(field, data)),
        b"ZOOM" => leftover!(ZoomField::parse_data(field, data)),
        _ => None
    }
}

#[test]
fn definitions_match_field_sizes() {
    let dump: BTreeMap<String, BTreeMap<String, Vec<usize>>> = serde_json::from_str(include_str!("../Fallout4.fields_dump.json")).unwrap();
    let code = |s: &str| FourCC(s.as_bytes().try_into().unwrap());
    let mut problems = Vec::new();

    for (record, fields) in &dump {
        for (field, sizes) in fields {
            // Counted lists, where a buffer of zeros does not fill the whole field
            if (record == "DEBR" && field == "DATA") || matches!(field.as_str(), "VMAD" | "MODT" | "MO2T" | "MO3T" | "MO4T" | "MO5T" | "DMDT" | "OBTS") || (record == "OMOD" && field == "DATA") || matches!((record.as_str(), field.as_str()), ("AMMO" | "PROJ", "NAM2")) {
                continue;
            }

            for size in sizes {
                match unused_bytes(&code(record), &code(field), &vec![0; *size]) {
                    Some(Ok(0)) => {}
                    Some(Ok(rest)) => problems.push(format!("{record}.{field}: {rest} of {size} bytes unused")),
                    Some(Err(())) => problems.push(format!("{record}.{field}: cannot parse {size} bytes")),
                    // Some RACE fields mean different things in different places, and most IMAD fields
                    // are animation curves with binary names. They are kept as unhandled bytes.
                    None if matches!(record.as_str(), "RACE" | "IMAD") => {}
                    None => problems.push(format!("{record}.{field}: no definition")),
                }
            }
        }
    }

    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}
