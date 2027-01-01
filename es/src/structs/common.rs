use crate::dev::*;

// Structures that are shared by more than one record type

// ====================================================================================================

/// Field data whose layout is not known yet. Every byte is kept.
#[derive(PartialEq, Eq, Clone, Default)]
pub struct RawBytes(pub Vec<u8>);

impl Parse<&[u8]> for RawBytes {
    fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        Ok((&i[i.len()..], Self(i.to_vec())))
    }
}

impl std::fmt::Debug for RawBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RawBytes({} bytes)", self.0.len())
    }
}

// ====================================================================================================

/// CTDA
#[derive(Debug, NomLE, PartialEq, Clone)]
pub struct ConditionData {
    /// Comparison operator in the top 3 bits, flags in the bottom 5
    pub operator_flags: u8,
    pub unused: [u8; 3],
    /// A float, or the FormId of a GLOB if [ConditionData::uses_global]
    pub comparison_value: [u8; 4],
    pub function: u16,
    pub unused2: u16,
    pub parameter1: u32,
    pub parameter2: u32,
    pub run_on: u32,
    pub reference: FormId,
    pub parameter3: i32,
}

/// What the result of a condition function is compared with
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ConditionValue {
    Float(f32),
    Global(FormId),
}

impl ConditionData {
    pub fn operator(&self) -> u8 {
        self.operator_flags >> 5
    }

    pub fn flags(&self) -> u8 {
        self.operator_flags & 0b0001_1111
    }

    pub fn uses_global(&self) -> bool {
        self.operator_flags & 0x04 != 0
    }

    pub fn value(&self) -> ConditionValue {
        if self.uses_global() {
            ConditionValue::Global(self.comparison_value.into())
        } else {
            ConditionValue::Float(f32::from_le_bytes(self.comparison_value))
        }
    }
}

// ====================================================================================================

/// EFIT
#[derive(Debug, NomLE, PartialEq, Clone)]
pub struct EffectItemData {
    pub magnitude: f32,
    pub area: u32,
    pub duration: u32,
}

// ====================================================================================================

/// DODT
#[derive(Debug, NomLE, PartialEq)]
pub struct DecalData {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub depth: f32,
    pub shininess: f32,
    pub parallax_scale: f32,
    pub parallax_passes: u8,
    pub flags: u8,
    pub alpha_threshold: u16,
    pub color: Color4,
}

// ====================================================================================================

/// DALC
#[derive(Debug, NomLE, PartialEq)]
pub struct DirectionalAmbientLighting {
    pub x_positive: Color4,
    pub x_negative: Color4,
    pub y_positive: Color4,
    pub y_negative: Color4,
    pub z_positive: Color4,
    pub z_negative: Color4,
    pub specular: Color4,
    pub scale: f32,
}

// ====================================================================================================

/// LVLO
#[derive(Debug, NomLE, PartialEq)]
pub struct LeveledEntry {
    pub level: u16,
    pub unused: u16,
    pub reference: FormId,
    pub count: u16,
    pub chance_none: u8,
    pub unused2: u8,
}

/// COED
#[derive(Debug, NomLE, PartialEq)]
pub struct LeveledEntryOwner {
    pub owner: FormId,
    /// Required rank if the owner is a faction, a GLOB FormId if it is an NPC
    pub rank_or_global: u32,
    pub item_condition: f32,
}

// ====================================================================================================

/// PLDT / PLVD
#[derive(Debug, NomLE, PartialEq, Eq)]
pub struct PackageLocation {
    pub type_: i32,
    /// Meaning depends on `type_`: a FormId, an object type or nothing
    pub value: u32,
    pub radius: u32,
    pub collection_index: Option<u32>,
}

// ====================================================================================================

/// One modification inside an object template or an OMOD
#[derive(Debug, NomLE, PartialEq)]
pub struct ObjectModInclude {
    pub modification: FormId,
    pub attach_point_index: u8,
    pub optional: u8,
    pub dont_use_all: u8,
}

/// One changed property inside an object template or an OMOD
#[derive(Debug, NomLE, PartialEq)]
pub struct ObjectModProperty {
    pub value_type: u8,
    pub unused: [u8; 3],
    pub function_type: u8,
    pub unused2: [u8; 3],
    pub property: u16,
    pub unused3: u16,
    /// Meaning depends on `value_type`
    pub value1: [u8; 4],
    pub value2: [u8; 4],
    pub step: f32,
}

/// OBTS
#[derive(Debug, NomLE, PartialEq)]
pub struct ObjectTemplate {
    pub include_count: u32,
    pub property_count: u32,
    pub level_min: u8,
    pub unused: u8,
    pub level_max: u8,
    pub unused2: u8,
    pub addon_index: i16,
    pub default: u8,
    #[nom(LengthCount = "le_u8")]
    pub keywords: Vec<FormId>,
    pub min_level_for_ranks: u8,
    pub alt_levels_per_tier: u8,
    #[nom(Count = "include_count")]
    pub includes: Vec<ObjectModInclude>,
    #[nom(Count = "property_count")]
    pub properties: Vec<ObjectModProperty>,
}
