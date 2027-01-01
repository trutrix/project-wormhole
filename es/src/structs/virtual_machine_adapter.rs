use project_wormhole_shared::prelude::ParseV;

use crate::{dev::*};


// TODO: Verify data, just because it parses doesn't mean it's correct!
#[derive(Debug, PartialEq)]
pub struct VirtualMachineAdapter {
    pub version: i16,
    pub object_format: i16,
    pub script_count: u16,
    pub scripts: Vec<VMADScriptEntry>,
    /// Script fragments of quests, dialog, packages, perks, scenes and terminals. Not parsed yet.
    pub fragments: RawBytes
}


impl Parse<&[u8]> for VirtualMachineAdapter {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, version) = le_i16(i)?;

        let (i, object_format) = le_i16(i)?;
        let (i, script_count) = le_u16(i)?;
        
        let mut loop_count = 0;
        let mut scripts = Vec::new();
        let mut remaining = i;

        // for debugging
        // if script_count > 0 {
        //     println!("VMAD Header: version: {}, format: {}, script_count: {}", version, object_format, script_count);
        // }

        while loop_count < script_count {
            let (i_new, script) = VMADScriptEntry::parsev(remaining, (version, object_format))?;
            scripts.push(script);
            loop_count += 1;
            remaining = i_new;
        }

        let (i, fragments) = RawBytes::parse(remaining)?;

        Ok((i, VirtualMachineAdapter { version, object_format, script_count, scripts, fragments }))
    }
}


#[derive(Debug, PartialEq)]
pub struct VMADScriptEntry {
    pub script_name: SizedString16,
    pub flags: VMADScriptFlags,
    pub property_count: u16,
    pub properties: Vec<VMADPropertyEntry>
}

/// The version, and the object format
impl ParseV<&[u8], (i16, i16)> for VMADScriptEntry {
    fn parsev(i: &[u8], (version, object_format): (i16, i16)) -> nom_derive::nom::IResult<&[u8], Self, nom_derive::nom::error::Error<&[u8]>> {
        let (i, script_name) = SizedString16::parse(i)?;
        //println!("Parsed VMAD script name: {}", script_name);
        let (i, flags) = if version >= 4 {
            VMADScriptFlags::parse(i)?
        } else {
            (i, VMADScriptFlags::empty())
        };
        let (i, property_count) = le_u16(i)?;
        if property_count == 0 {
            return Ok((i, VMADScriptEntry { script_name, flags, property_count, properties: Vec::new() }) )
        }
        let (i, properties) = nom::multi::count(|i| VMADPropertyEntry::parsev(i, object_format), property_count as usize)(i)?;

        Ok((i, VMADScriptEntry { script_name, flags, property_count, properties }) )
    }
}

#[derive(Debug, PartialEq)]
pub struct VMADPropertyEntry {
    pub name: SizedString16,
    pub type_: VMADPropertyType,
    pub flags: u8,
    pub value: VMADPropertyValue
}


/// The object format
impl ParseV<&[u8], i16> for VMADPropertyEntry {
    fn parsev(i: &[u8], object_format: i16) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, name) = SizedString16::parse(i)?;
        let (i, type_) = VMADPropertyType::parse(i)?;
        let (i, flags) = le_u8(i)?;

        match type_ {
            VMADPropertyType::Null => {
                // Null
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Null }))
            }
            VMADPropertyType::Object => {
                // Object
                let (i, value) = VMADObjectRef::parsev(i, object_format)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Object(value) }))
            },
            VMADPropertyType::String => {
                // String
                let (i, value) = SizedString16::parse(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::String(value) }))
            },
            VMADPropertyType::Int => {
                // Int
                let (i, value) = le_i32(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Int(value) }))
            },
            VMADPropertyType::Float => {
                // Float
                let (i, value) = le_f32(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Float(value) }))
            },
            VMADPropertyType::Bool => {
                // Bool
                let (i, value) = le_u8(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Bool(value != 0) }))
            },
            // 6 => {
            //     // Null
            //     Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Null }))
            // },
            VMADPropertyType::Struct => {
                // Unsupported
                let (i, value) = SubStruct::parsev(i, object_format)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Struct(value) }))
            }
            VMADPropertyType::ObjectArray => {
                // Object Array
                let (i, item_count) = le_u32(i)?;
                let (i, values) = nom::multi::count(|i| VMADObjectRef::parsev(i, object_format), item_count as usize)(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::ObjectArray(values) }))
            },
            VMADPropertyType::StringArray => {
                // String Array
                let (i, item_count) = le_u32(i)?;
                let (i, values) = nom::multi::count(SizedString16::parse, item_count as usize)(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::StringArray(values) }))
            },
            VMADPropertyType::IntArray => {
                // Int Array
                let (i, item_count) = le_u32(i)?;
                let (i, values) = nom::multi::count(le_i32, item_count as usize)(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::IntArray(values) }))
            },
            VMADPropertyType::FloatArray => {
                // Float Array
                let (i, item_count) = le_u32(i)?;
                let (i, values) = nom::multi::count(le_f32, item_count as usize)(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::FloatArray(values) }))
            },
            VMADPropertyType::BoolArray => {
                // Bool Array
                let (i, item_count) = le_u32(i)?;
                let (i, raw_values) = nom::multi::count(le_u8, item_count as usize)(i)?;
                let values: Vec<bool> = raw_values.iter().map(|&b| b != 0).collect();
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::BoolArray(values) }))
            },
            VMADPropertyType::VarArray => {
                // The layout is unknown, so nothing after this could be read correctly
                Err(nom::Err::Error(nom::error::Error::new(i, nom::error::ErrorKind::Switch)))
            },
            VMADPropertyType::StructArray => {
                // Struct Array
                let (i, item_count) = le_u32(i)?;
                let (i, values) = nom::multi::count(|i| SubStruct::parsev(i, object_format), item_count as usize)(i)?;
                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::StructArray(values)}))
            }
            VMADPropertyType::Var => {
                // #[cfg(debug_assertions)]
                // println!("Encountered var");
                // TODO

                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Var}))
            }
            _ => {

                #[cfg(debug_assertions)]
                {
                    println!("Encountered unsupported VMAD property type: {:?} for {}", type_, name);
                }


                Ok((i, VMADPropertyEntry { name, type_, flags, value: VMADPropertyValue::Unsupported}))
            }
            
        }

    }
}

// ====================================================================================================

#[derive(Debug, PartialEq)]
pub enum VMADPropertyValue {
    Null, // 0, 6
    Object(VMADObjectRef), // 1
    String(SizedString16), // 2
    Int(i32), // 3
    Float(f32), // 4
    Bool(bool), // 5
    Struct(SubStruct), // 7
    Var, // 8
    ObjectArray(Vec<VMADObjectRef>), // 11
    StringArray(Vec<SizedString16>), // 12
    IntArray(Vec<i32>), // 13
    FloatArray(Vec<f32>), // 14
    BoolArray(Vec<bool>), // 15
    VarArray, // 16
    StructArray(Vec<SubStruct>), // 17
    Unsupported
}

// ====================================================================================================

#[derive(Debug, NomLE, PartialEq)]
#[repr(u8)]
pub enum VMADPropertyType {
    // Singles
    Null = 0,
    Object = 1,
    String = 2,
    Int = 3,
    Float = 4,
    Bool = 5,
    Struct = 7,
    Var = 8,
    // Lists
    ObjectArray = 11,
    StringArray = 12,
    IntArray = 13,
    FloatArray = 14,
    BoolArray = 15,
    VarArray = 16,
    StructArray = 17,
    Unsupported
}

// ====================================================================================================

#[derive(Debug, PartialEq)]
pub enum VMADObjectRef {
    V1((FormId, u16, u16)),
    V2((u16, u16, FormId))
}


pub fn depth_to_space(depth: u8) -> String {
    let mut s = String::new();
    for _ in 0..depth {
        s.push_str("  ");
    }
    s
}


bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VMADScriptFlags: u8 {
        const NONE = 0x00;
        const EDITED = 0x01;
        const UNKNOWN1 = 0x02;
        const REMOVED = 0x04;
    }
}

impl Parse<&[u8]> for VMADScriptFlags {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, raw) = le_u8(i)?;
        Ok((i, VMADScriptFlags::from_bits_truncate(raw)))
    }
}


// ====================================================================================================

#[derive(Debug, PartialEq)]
pub struct SubStruct {
    pub values: Vec<VMADPropertyEntry>
}

impl ParseV<&[u8], i16> for SubStruct {
    fn parsev(i: &[u8], object_format: i16) -> IResult<&[u8], Self> {
        let (i, member_count) = le_u32(i)?;
        let (i, values) = nom::multi::count(|i| VMADPropertyEntry::parsev(i, object_format), member_count as usize)(i)?;
        Ok((i, Self { values }))
    }
}

impl ParseV<&[u8], i16> for VMADObjectRef {
    fn parsev(i: &[u8], object_format: i16) -> IResult<&[u8], Self> {
        if object_format == 1 {
            let (i, form_id) = FormId::parse(i)?;
            let (i, alias) = le_u16(i)?;
            let (i, unused) = le_u16(i)?;
            Ok((i, Self::V1((form_id, alias, unused))))
        } else {
            let (i, unused) = le_u16(i)?;
            let (i, alias) = le_u16(i)?;
            let (i, form_id) = FormId::parse(i)?;
            Ok((i, Self::V2((unused, alias, form_id))))
        }
    }
}