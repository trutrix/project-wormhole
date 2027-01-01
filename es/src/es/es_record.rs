use nom_derive::nom::error;

use crate::{
    dev::*,
    es::{check::{CheckField, FieldCheck}, es_object::ESObject},
    records::*,
    traits::{ParseAllocated, ParseAllocated2, record::RecordTraits2},
};
//use bitflags::bitflags;

#[derive(Debug)]
pub enum ESRecordTyped {
    /// No definition for this record type, or its data could not be read. Keeps the original data.
    Unhandled(ESRecordHeader, RawBytes),
    AACT(AACT::Action),
    ACHR(ACHR::ActorReference),
    ACTI(ACTI::Activator),
    ADDN(ADDN::AddonNode),
    AECH(AECH::AudioEffectChain),
    ALCH(ALCH::Alchemy),
    AMDL(AMDL::AimModel),
    AMMO(AMMO::Ammo),
    ANIO(ANIO::AnimatedObject),
    AORU(AORU::AttractionRule),
    ARMA(ARMA::ArmorAddon),
    ARMO(ARMO::Armor),
    ARTO(ARTO::ArtObject),
    ASPC(ASPC::AcousticSpace),
    ASTP(ASTP::AssociationType),
    AVIF(AVIF::ActorValueInformation),
    BNDS(BNDS::BendableSpline),
    BOOK(BOOK::Book),
    BPTD(BPTD::BodyPartData),
    CAMS(CAMS::CameraShot),
    CELL(CELL::Cell),
    CLAS(CLAS::Class),
    CLFM(CLFM::Color),
    CLMT(CLMT::Climate),
    CMPO(CMPO::Component),
    COBJ(COBJ::ConstructibleObject),
    COLL(COLL::CollisionLayer),
    CONT(CONT::Container),
    CPTH(CPTH::CameraPath),
    CSTY(CSTY::CombatStyle),
    DEBR(DEBR::Debris),
    DFOB(DFOB::DefaultObject),
    DIAL(DIAL::Dialog),
    DLBR(DLBR::DialogBranch),
    DLVW(DLVW::DialogView),
    DMGT(DMGT::DamageType),
    DOBJ(DOBJ::DefaultObjects),
    DOOR(DOOR::Door),
    ECZN(ECZN::EncounterZone),
    EFSH(EFSH::EffectShader),
    ENCH(ENCH::ObjectEffect),
    EQUP(EQUP::EquipType),
    EXPL(EXPL::Explosion),
    FACT(FACT::Faction),
    FLOR(FLOR::Flora),
    FLST(FLST::FormIdList),
    FSTP(FSTP::Footstep),
    FSTS(FSTS::FootstepSet),
    FURN(FURN::Furniture),
    GDRY(GDRY::Godray),
    GLOB(GLOB::Global),
    GMST(GMST::GameSetting),
    GRAS(GRAS::Grass),
    HAZD(HAZD::Hazard),
    HDPT(HDPT::HeadPart),
    IDLE(IDLE::IdleAnimation),
    IDLM(IDLM::IdleMarker),
    IMAD(IMAD::ImageSpaceAdapter),
    IMGS(IMGS::ImageSpace),
    INFO(INFO::DialogResponse),
    INGR(INGR::Ingredient),
    INNR(INNR::InstanceNamingRules),
    IPCT(IPCT::Impact),
    IPDS(IPDS::ImpactDataSet),
    KEYM(KEYM::Key),
    KSSM(KSSM::KeywordSoundMapping),
    KYWD(KYWD::Keyword),
    LAND(LAND::Landscape),
    LAYR(LAYR::Layer),
    LCRT(LCRT::LocationReferenceType),
    LCTN(LCTN::Location),
    LENS(LENS::LensFlare),
    LGTM(LGTM::LightingTemplate),
    LIGH(LIGH::Light),
    LSCR(LSCR::LoadingScreen),
    LTEX(LTEX::LandscapeTexture),
    LVLI(LVLI::LeveledItem),
    LVLN(LVLN::LeveledNPC),
    MATO(MATO::MaterialObject),
    MATT(MATT::MaterialType),
    MESG(MESG::Message),
    MGEF(MGEF::MagicEffect),
    MISC(MISC::MiscItem),
    MOVT(MOVT::MovementType),
    MSTT(MSTT::MoveableStatic),
    MSWP(MSWP::MaterialSwap),
    MUSC(MUSC::MusicType),
    MUST(MUST::MusicTrack),
    NAVI(NAVI::NavigationMeshInfoMap),
    NAVM(NAVM::NavigationMesh),
    NOCM(NOCM::NavObstacleManager),
    NOTE(NOTE::Note),
    NPC_(NPC_::NonPlayerCharacter),
    OMOD(OMOD::ObjectModification),
    OTFT(OTFT::Outfit),
    OVIS(OVIS::ObjectVisibility),
    PACK(PACK::Package),
    PERK(PERK::Perk),
    PGRE(PGRE::PlacedGrenade),
    PHZD(PHZD::PlayerHazard),
    PKIN(PKIN::PackIn),
    PMIS(PMIS::PlacedMissle),
    PROJ(PROJ::Projectile),
    QUST(QUST::Quest),
    RACE(RACE::Race),
    REFR(REFR::RecordReference),
    REGN(REGN::Region),
    RELA(RELA::Relationship),
    REVB(REVB::Reverb),
    RFCT(RFCT::VisualEffect),
    RFGP(RFGP::ReferenceGroup),
    SCCO(SCCO::SceneCollection),
    SCEN(SCEN::Scene),
    SCOL(SCOL::StaticCollection),
    SCSN(SCSN::AudioCategorySnapshot),
    SMBN(SMBN::StoryManagerBranchNode),
    SMEN(SMEN::StoryManagerEventNode),
    SMQN(SMQN::StoryManagerQuestNode),
    SNCT(SNCT::SoundCategory),
    SNDR(SNDR::SoundDescriptor),
    SOPM(SOPM::SoundOutputModel),
    SOUN(SOUN::SoundMarker),
    SPEL(SPEL::Spell),
    SPGD(SPGD::ShaderParticleGeometry),
    STAG(STAG::SoundTag),
    STAT(STAT::Static),
    TACT(TACT::TalkingActivator),
    TERM(TERM::Terminal),
    TES4(TES4::FileHeader),
    TREE(TREE::Tree),
    TRNS(TRNS::Transform),
    TXST(TXST::TextureSet),
    VTYP(VTYP::VoiceType),
    WATR(WATR::Water),
    WEAP(WEAP::Weapon),
    WRLD(WRLD::Worldspace),
    WTHR(WTHR::Weather),
    ZOOM(ZOOM::Zoom),
}

// ===================================================================================================

impl nom_derive::Parse<&[u8]> for ESRecordTyped {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, (header, raw)) = alloc_record(i)?;
        let record = Self::parse_allocated(header, raw).map_err(nom::Err::Error)?;
        Ok((i, record))
    }
}

// ====================================================================================================

/// Writes out the matches that need one arm for every record type
macro_rules! typed_records {
    ($($iden:literal => $variant:ident($type:ty)),* $(,)?) => {
        impl ESRecordTyped {
            /// `None` if there is no definition, or if the data could not be read
            fn parse_known(header: &ESRecordHeader, raw: &[u8]) -> Option<Self> {
                match &header.iden.0 {
                    $($iden => ParseAllocated::parse_allocated(RecordHeader::from(header), raw).ok().map(Self::$variant),)*
                    _ => None
                }
            }

            pub fn form_id(&self) -> &FormId {
                match self {
                    Self::Unhandled(header, _) => &header.form_id,
                    $(Self::$variant(record) => &record.get_record_header().form_id,)*
                }
            }

            pub fn iden(&self) -> &FourCC {
                match self {
                    Self::Unhandled(header, _) => &header.iden,
                    $(Self::$variant(record) => &record.get_record_header().iden,)*
                }
            }

            /// The size in the header. For compressed records this is the compressed size.
            pub fn size(&self) -> &u32 {
                match self {
                    Self::Unhandled(header, _) => &header.size,
                    $(Self::$variant(record) => &record.get_record_header().size,)*
                }
            }
        }

        /// If there is a definition for this kind of record
        pub fn is_defined(record: &FourCC) -> bool {
            matches!(&record.0, $($iden)|*)
        }

        /// Check the data of one field against the definition of its record
        pub fn check_field(record: &FourCC, field: &FourCC, data: &[u8]) -> FieldCheck {
            match &record.0 {
                $($iden => <$type as CheckField>::check_field(field, data),)*
                _ => FieldCheck::Undefined
            }
        }
    };
}

typed_records! {
    b"AACT" => AACT(AACT::Action),
    b"ACHR" => ACHR(ACHR::ActorReference),
    b"ACTI" => ACTI(ACTI::Activator),
    b"ADDN" => ADDN(ADDN::AddonNode),
    b"AECH" => AECH(AECH::AudioEffectChain),
    b"ALCH" => ALCH(ALCH::Alchemy),
    b"AMDL" => AMDL(AMDL::AimModel),
    b"AMMO" => AMMO(AMMO::Ammo),
    b"ANIO" => ANIO(ANIO::AnimatedObject),
    b"AORU" => AORU(AORU::AttractionRule),
    b"ARMA" => ARMA(ARMA::ArmorAddon),
    b"ARMO" => ARMO(ARMO::Armor),
    b"ARTO" => ARTO(ARTO::ArtObject),
    b"ASPC" => ASPC(ASPC::AcousticSpace),
    b"ASTP" => ASTP(ASTP::AssociationType),
    b"AVIF" => AVIF(AVIF::ActorValueInformation),
    b"BNDS" => BNDS(BNDS::BendableSpline),
    b"BOOK" => BOOK(BOOK::Book),
    b"BPTD" => BPTD(BPTD::BodyPartData),
    b"CAMS" => CAMS(CAMS::CameraShot),
    b"CELL" => CELL(CELL::Cell),
    b"CLAS" => CLAS(CLAS::Class),
    b"CLFM" => CLFM(CLFM::Color),
    b"CLMT" => CLMT(CLMT::Climate),
    b"CMPO" => CMPO(CMPO::Component),
    b"COBJ" => COBJ(COBJ::ConstructibleObject),
    b"COLL" => COLL(COLL::CollisionLayer),
    b"CONT" => CONT(CONT::Container),
    b"CPTH" => CPTH(CPTH::CameraPath),
    b"CSTY" => CSTY(CSTY::CombatStyle),
    b"DEBR" => DEBR(DEBR::Debris),
    b"DFOB" => DFOB(DFOB::DefaultObject),
    b"DIAL" => DIAL(DIAL::Dialog),
    b"DLBR" => DLBR(DLBR::DialogBranch),
    b"DLVW" => DLVW(DLVW::DialogView),
    b"DMGT" => DMGT(DMGT::DamageType),
    b"DOBJ" => DOBJ(DOBJ::DefaultObjects),
    b"DOOR" => DOOR(DOOR::Door),
    b"ECZN" => ECZN(ECZN::EncounterZone),
    b"EFSH" => EFSH(EFSH::EffectShader),
    b"ENCH" => ENCH(ENCH::ObjectEffect),
    b"EQUP" => EQUP(EQUP::EquipType),
    b"EXPL" => EXPL(EXPL::Explosion),
    b"FACT" => FACT(FACT::Faction),
    b"FLOR" => FLOR(FLOR::Flora),
    b"FLST" => FLST(FLST::FormIdList),
    b"FSTP" => FSTP(FSTP::Footstep),
    b"FSTS" => FSTS(FSTS::FootstepSet),
    b"FURN" => FURN(FURN::Furniture),
    b"GDRY" => GDRY(GDRY::Godray),
    b"GLOB" => GLOB(GLOB::Global),
    b"GMST" => GMST(GMST::GameSetting),
    b"GRAS" => GRAS(GRAS::Grass),
    b"HAZD" => HAZD(HAZD::Hazard),
    b"HDPT" => HDPT(HDPT::HeadPart),
    b"IDLE" => IDLE(IDLE::IdleAnimation),
    b"IDLM" => IDLM(IDLM::IdleMarker),
    b"IMAD" => IMAD(IMAD::ImageSpaceAdapter),
    b"IMGS" => IMGS(IMGS::ImageSpace),
    b"INFO" => INFO(INFO::DialogResponse),
    b"INGR" => INGR(INGR::Ingredient),
    b"INNR" => INNR(INNR::InstanceNamingRules),
    b"IPCT" => IPCT(IPCT::Impact),
    b"IPDS" => IPDS(IPDS::ImpactDataSet),
    b"KEYM" => KEYM(KEYM::Key),
    b"KSSM" => KSSM(KSSM::KeywordSoundMapping),
    b"KYWD" => KYWD(KYWD::Keyword),
    b"LAND" => LAND(LAND::Landscape),
    b"LAYR" => LAYR(LAYR::Layer),
    b"LCRT" => LCRT(LCRT::LocationReferenceType),
    b"LCTN" => LCTN(LCTN::Location),
    b"LENS" => LENS(LENS::LensFlare),
    b"LGTM" => LGTM(LGTM::LightingTemplate),
    b"LIGH" => LIGH(LIGH::Light),
    b"LSCR" => LSCR(LSCR::LoadingScreen),
    b"LTEX" => LTEX(LTEX::LandscapeTexture),
    b"LVLI" => LVLI(LVLI::LeveledItem),
    b"LVLN" => LVLN(LVLN::LeveledNPC),
    b"MATO" => MATO(MATO::MaterialObject),
    b"MATT" => MATT(MATT::MaterialType),
    b"MESG" => MESG(MESG::Message),
    b"MGEF" => MGEF(MGEF::MagicEffect),
    b"MISC" => MISC(MISC::MiscItem),
    b"MOVT" => MOVT(MOVT::MovementType),
    b"MSTT" => MSTT(MSTT::MoveableStatic),
    b"MSWP" => MSWP(MSWP::MaterialSwap),
    b"MUSC" => MUSC(MUSC::MusicType),
    b"MUST" => MUST(MUST::MusicTrack),
    b"NAVI" => NAVI(NAVI::NavigationMeshInfoMap),
    b"NAVM" => NAVM(NAVM::NavigationMesh),
    b"NOCM" => NOCM(NOCM::NavObstacleManager),
    b"NOTE" => NOTE(NOTE::Note),
    b"NPC_" => NPC_(NPC_::NonPlayerCharacter),
    b"OMOD" => OMOD(OMOD::ObjectModification),
    b"OTFT" => OTFT(OTFT::Outfit),
    b"OVIS" => OVIS(OVIS::ObjectVisibility),
    b"PACK" => PACK(PACK::Package),
    b"PERK" => PERK(PERK::Perk),
    b"PGRE" => PGRE(PGRE::PlacedGrenade),
    b"PHZD" => PHZD(PHZD::PlayerHazard),
    b"PKIN" => PKIN(PKIN::PackIn),
    b"PMIS" => PMIS(PMIS::PlacedMissle),
    b"PROJ" => PROJ(PROJ::Projectile),
    b"QUST" => QUST(QUST::Quest),
    b"RACE" => RACE(RACE::Race),
    b"REFR" => REFR(REFR::RecordReference),
    b"REGN" => REGN(REGN::Region),
    b"RELA" => RELA(RELA::Relationship),
    b"REVB" => REVB(REVB::Reverb),
    b"RFCT" => RFCT(RFCT::VisualEffect),
    b"RFGP" => RFGP(RFGP::ReferenceGroup),
    b"SCCO" => SCCO(SCCO::SceneCollection),
    b"SCEN" => SCEN(SCEN::Scene),
    b"SCOL" => SCOL(SCOL::StaticCollection),
    b"SCSN" => SCSN(SCSN::AudioCategorySnapshot),
    b"SMBN" => SMBN(SMBN::StoryManagerBranchNode),
    b"SMEN" => SMEN(SMEN::StoryManagerEventNode),
    b"SMQN" => SMQN(SMQN::StoryManagerQuestNode),
    b"SNCT" => SNCT(SNCT::SoundCategory),
    b"SNDR" => SNDR(SNDR::SoundDescriptor),
    b"SOPM" => SOPM(SOPM::SoundOutputModel),
    b"SOUN" => SOUN(SOUN::SoundMarker),
    b"SPEL" => SPEL(SPEL::Spell),
    b"SPGD" => SPGD(SPGD::ShaderParticleGeometry),
    b"STAG" => STAG(STAG::SoundTag),
    b"STAT" => STAT(STAT::Static),
    b"TACT" => TACT(TACT::TalkingActivator),
    b"TERM" => TERM(TERM::Terminal),
    b"TES4" => TES4(TES4::FileHeader),
    b"TREE" => TREE(TREE::Tree),
    b"TRNS" => TRNS(TRNS::Transform),
    b"TXST" => TXST(TXST::TextureSet),
    b"VTYP" => VTYP(VTYP::VoiceType),
    b"WATR" => WATR(WATR::Water),
    b"WEAP" => WEAP(WEAP::Weapon),
    b"WRLD" => WRLD(WRLD::Worldspace),
    b"WTHR" => WTHR(WTHR::Weather),
    b"ZOOM" => ZOOM(ZOOM::Zoom),
}

// ====================================================================================================

impl ParseAllocated<ESRecordHeader, &[u8]> for ESRecordTyped {
    fn parse_allocated(
        header: ESRecordHeader,
        raw: &[u8],
    ) -> Result<Self, nom::error::Error<&[u8]>> {
        Ok(Self::parse_known(&header, raw)
            .unwrap_or_else(|| Self::Unhandled(header, RawBytes(raw.to_vec()))))
    }
}

// ===================================================================================================

impl ESObject for ESRecordTyped {
    fn header_size_value(&self) -> &u32 {
        self.size()
    }

    fn is_group(&self) -> bool {
        false
    }

    fn as_record(&self) -> Option<&ESRecordTyped> {
        Some(self)
    }
}

impl ESRecordTrait for ESRecordTyped {
    fn record_iden(&self) -> &FourCC {
        self.iden()
    }

    fn record_size(&self) -> &u32 {
        self.size()
    }

    fn record_form_id(&self) -> &FormId {
        self.form_id()
    }
}

// ===================================================================================================

/// Size NOT INCLUDING header, unlike [ESGroupHeader]
#[derive(Debug, Eq, PartialEq, NomLE, Clone)]
#[cfg_attr(feature = "speedy", derive(Readable, Writable))]
pub struct ESRecordHeader {
    pub iden: FourCC,
    pub size: u32,
    pub flags: ESRecordFlags,
    pub form_id: FormId,
    pub version_control: ESVersionControl,
}

// ====================================================================================================

impl From<&ESRecordHeader> for RecordHeader {
    fn from(value: &ESRecordHeader) -> Self {
        RecordHeader {
            iden: value.iden.clone(),
            size: value.size,
            flags: RecordFlags2::from_bits_retain(value.flags.0),
            form_id: value.form_id,
            version_control: VersionControl {
                timestamp: ESMTimestamp(value.version_control.timestamp.0),
                users: value.version_control.users,
                form: value.version_control.form,
                revision: value.version_control.revision,
            },
        }
    }
}

// ====================================================================================================

#[derive(Debug, NomLE, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "speedy", derive(Readable, Writable))]
pub struct ESVersionControl {
    pub timestamp: ESTimestamp,
    pub users: [u8; 2],
    pub form: u16,
    pub revision: u16,
}

// ====================================================================================================

/// Assuming the timestamp is the same in Fallout 4 as SkyrimSE. Add 2000 to get full year
///
/// Binary format:
/// ```text
///    YYYYYYY MMMM DDDDD
/// 0b 0000000 0000 11111
/// ```
///
#[derive(NomLE, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "speedy", derive(Readable, Writable))]
pub struct ESTimestamp(pub u16);

// ====================================================================================================

impl ESTimestamp {
    /// Mask out first 11 bits so only day is remaining
    ///
    /// `self.0 & 0b0000000000011111`
    pub fn day(&self) -> u16 {
        self.0 & 0b0000000000011111
    }

    /// Shift right 5 (to erase day), then mask out first 7 (to erase year)
    ///
    /// `self.0 >> 5 & 0b00000001111`
    pub fn month(&self) -> u16 {
        self.0 >> 5 & 0b00000001111
    }

    /// Bitshift right 9 to keep only the year.
    ///
    /// `self.0 >> 9`
    ///
    /// Add 2000 to this to display the correct millenia
    pub fn year(&self) -> u16 {
        self.0 >> 9
    }
}

// ====================================================================================================

impl ESTimestamp {
    pub fn is_null(&self) -> bool {
        self.0 == 0
    }
}

// ====================================================================================================

impl std::fmt::Debug for ESTimestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:04}/{:02}/{:02}",
            self.year(),
            self.month(),
            self.day()
        )
    }
}

// ====================================================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, NomLE)]
#[cfg_attr(feature = "speedy", derive(Readable, Writable))]
pub struct ESRecordFlags(pub u32);

// ====================================================================================================

impl ESRecordFlags {
    /// The record data is a u32 with the real size, followed by zlib data
    pub fn compressed(&self) -> bool {
        self.0 & 0x00040000 != 0
    }
}

// ====================================================================================================

// Bitflags has problems with derives, just keep the basic compressed flag for now
// Each record has its own flags anyway

// bitflags! {
//     /// Represents a set of flags.
//     #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
//     pub struct ESRecordFlags: u32 {
//         /// The value `A`, at bit position `0`.

//         /// The data is compressed.
//         const COMPRESSED = 0x00040000;

//         const TES4_MASTER = 0x1;
//         const UNKNOWN_FLAG_2 = 0x2;
//         const UNKNOWN_FLAG_4 = 0x4;
//         const DELETED_GROUP = 0x10;
//         const DELETED_RECORD = 0x20;
//         const GLOB_CONSTANT = 0x40;
//         const REFR_HIDDEN = 0x40;
//         const TES4_LOCALIZED = 0x80;
//         const MUST_UPDATE_ANIMS = 0x100;
//         const REFR_INACCESSIBLE = 0x100;
//         const TES4_LIGHT_MASTER = 0x200;
//         const REFR_HIDDEN2 = 0x200;
//         const ACHR_STARTS_DEAD = 0x200;
//         const REFR_MOTION_BLUR_CASTS_SHADOWS = 0x200;
//         const QUEST_ITEM = 0x400;
//         const PERSISTENT_REFERENCE = 0x400;
//         const LSCR_DISPLAYS_IN_MAIN_MENU = 0x400;
//         const INITIALLY_DISABLED = 0x800;
//         const IGNORED = 0x1000;
//         const UNKNOWN_FLAG_2000 = 0x2000;
//         const VISIBLE_WHEN_DISTANT = 0x8000;
//         const ACTI_RANDOM_ANIMATION_START = 0x10000;
//         const ACTI_DANGEROUS = 0x20000;
//         const OFF_LIMITS = 0x20000;
//         const CANT_WAIT = 0x80000;
//         const ACTI_IGNORE_OBJECT_INTERACTION = 0x100000;
//         const IS_MARKER = 0x800000;
//         const ACTI_OBSTACLE = 0x2000000;
//         const REFR_NO_AI_ACQUIRE = 0x2000000;
//         const NAVMESH_GEN_FILTER = 0x4000000;
//         const NAVMESH_GEN_BOUNDING_BOX = 0x8000000;
//         const FURN_MUST_EXIT_TO_TALK = 0x10000000;
//         const REFR_REFLECTED_BY_AUTO_WATER = 0x10000000;
//         const FURN_CHILD_CAN_USE = 0x20000000;
//         const IDLM_CHILD_CAN_USE = 0x20000000;
//         const REFR_DONT_HAVOK_SETTLE = 0x20000000;
//         const NAVMESH_GEN_GROUND = 0x40000000;
//         const REFR_NORESPAWN = 0x40000000;
//         const REFR_MULTIBOUND = 0x80000000;
//     }
// }

// ====================================================================================================

pub fn alloc_record(i: &[u8]) -> IResult<&[u8], (ESRecordHeader, &[u8]), nom::error::Error<&[u8]>> {
    let orig = i;
    let (i, header) = ESRecordHeader::parse(i)?;

    // The size of a group includes its header, so reading one as a record would go out of step
    if &header.iden.0 == b"GRUP" {
        return Err(nom::Err::Error(nom::error::Error::new(
            orig,
            nom::error::ErrorKind::Tag,
        )));
    }

    let (i, raw) = take(header.size)(i)?;
    Ok((i, (header, raw)))
}

// ====================================================================================================

#[derive(Debug)]
pub struct ESRecord<T> {
    pub header: ESRecordHeader,
    pub data: Vec<T>,
}

// ====================================================================================================

impl<'a, T: Parse<&'a [u8]>> ParseAllocated<ESRecordHeader, &'a [u8]> for ESRecord<T> {
    fn parse_allocated(
        header: ESRecordHeader,
        raw: &'a [u8],
    ) -> Result<Self, error::Error<&'a [u8]>> {
        match Self::parse_allocated2(header, raw) {
            Ok((_, record)) => Ok(record),
            Err(_) => Err(error::Error::new(raw, error::ErrorKind::Fail)),
        }
    }
}

impl<'a, T: Parse<&'a [u8]>> ParseAllocated2<ESRecordHeader, &'a [u8]> for ESRecord<T> {
    fn parse_allocated2(header: ESRecordHeader, raw: &'a [u8]) -> IResult<&'a [u8], Self> {
        // T may borrow from `raw`, so there is nowhere to keep decompressed data.
        // ESRecordTyped handles compressed records.
        if header.flags.compressed() {
            return Err(nom::Err::Error(error::Error::new(raw, error::ErrorKind::Verify)));
        }

        let (_, data) = many0(T::parse)(raw)?;
        Ok((&[], ESRecord { header, data }))
    }
}

// ====================================================================================================

impl<'a, T> Parse<&'a [u8]> for ESRecord<T>
where
    T: Parse<&'a [u8]>,
{
    fn parse(i: &'a [u8]) -> IResult<&'a [u8], Self, error::Error<&'a [u8]>> {
        let (i, (header, raw)) = alloc_record(i)?;
        let (_, result) = ESRecord::parse_allocated2(header, raw)?;
        Ok((i, result))
    }
}

// ====================================================================================================

/// Common functions for all records
pub trait ESRecordTrait: Send + Sync {
    fn record_iden(&self) -> &FourCC;
    fn record_form_id(&self) -> &FormId;
    fn record_size(&self) -> &u32;
}

// ====================================================================================================

/// Implement [ESObject] for anything that implements [ESRecord]
impl ESObject for dyn ESRecordTrait {
    fn header_size_value(&self) -> &u32 {
        self.record_size()
    }
    fn is_group(&self) -> bool {
        false
    }
}

impl<T: Send + Sync> ESRecordTrait for ESRecord<T> {
    fn record_iden(&self) -> &FourCC {
        &self.header.iden
    }

    fn record_form_id(&self) -> &FormId {
        &self.header.form_id
    }

    fn record_size(&self) -> &u32 {
        &self.header.size
    }
}

impl<'a, T> ESRecord<T>
where
    T: Parse<&'a [u8]> + Send + Sync + 'static,
{
    pub fn parse_as_object(i: &'a [u8]) -> IResult<&'a [u8], Box<dyn ESObject>> {
        let (i, (header, raw)) = alloc_record(i)?;
        let (_, result) = Self::parse_allocated(header, raw)?;
        Ok((i, Box::new(result)))
    }

    pub fn parse_allocated(header: ESRecordHeader, raw: &'a [u8]) -> IResult<&'a [u8], Self> {
        Self::parse_allocated2(header, raw)
    }
}

impl<T: Send + Sync> ESObject for ESRecord<T> {
    fn header_size_value(&self) -> &u32 {
        &self.header.size
    }
    fn is_group(&self) -> bool {
        false
    }
}

// ====================================================================================================

pub struct ESRecordRaw<'es> {
    pub header: RecordHeader,
    pub raw: &'es [u8],
}
