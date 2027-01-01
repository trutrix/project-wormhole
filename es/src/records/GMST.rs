use project_wormhole_proc::define_record3;

use crate::{dev::*, es::ESMError};

define_record3! {
    "iden": b"GMST";
    "name": GameSetting;
    "fields": [
        EditorId;
        b"DATA", Value, Vec<u8>;
    ];
    "flags": [
        0x00000001, IsImportant;
    ];
}

impl GameSetting {
    pub fn get_value(&self) -> Result<EGameSettingValue, ESMError> {
        let missing = |name: &str| ESMError::GameSetting(format!("GameSetting::get_value() {name} is missing"));

        let edid = self.data.iter().find_map(|f| match f {
            GameSettingField::EditorId(id) => Some(id),
            _ => None
        }).ok_or_else(|| missing("EditorId"))?;

        let raw_value = self.data.iter().find_map(|f| match f {
            GameSettingField::Value(value) => Some(value),
            _ => None
        }).ok_or_else(|| missing("Value"))?;

        let first = raw_value.first().copied().ok_or_else(|| missing("Value"))?;
        let bytes: [u8; 4] = raw_value.get(0..4).and_then(|b| b.try_into().ok()).unwrap_or([first, 0, 0, 0]);

        match edid.0.chars().nth(0) {
            Some(c) => {
                match c {
                    'b' => {
                        let value = first != 0;
                        Ok(EGameSettingValue::Boolean(value))
                    }
                    'i' => {
                        let value = i32::from_le_bytes(bytes);
                        Ok(EGameSettingValue::Integer(value))
                    }
                    'f' => {
                        let value = f32::from_le_bytes(bytes);
                        Ok(EGameSettingValue::Float(value))
                    }
                    's' | 'S' => {
                        // In localized files this is the 4 byte id of a string in the string tables.
                        // Use the Value field directly for those.
                        let value = String::from_utf8_lossy(raw_value).trim_end_matches('\0').to_string();
                        Ok(EGameSettingValue::String(value))
                    }
                    'c' => {
                        let value = first as char;
                        Ok(EGameSettingValue::Char(value))
                    }
                    'h' => {
                        let value = first as char;
                        Ok(EGameSettingValue::HexChar(value))
                    }
                    'u' => {
                        let value = u32::from_le_bytes(bytes);
                        Ok(EGameSettingValue::UnsignedInt(value))
                    }
                    'r' => {
                        let value = u32::from_le_bytes(bytes);
                        Ok(EGameSettingValue::RGB(value))
                    }
                    'a' => {
                        let value = u32::from_le_bytes(bytes);
                        Ok(EGameSettingValue::RGBA(value))
                    }
                    _ => {
                        Ok(EGameSettingValue::Unknown(c as u8, raw_value.clone()))
                    }
                }
            }
            None => {
                Err(ESMError::GameSetting("GameSetting::get_value() EditorId is empty".to_string()))
            }
        }
    }
}

// b	boolean	uint32	0	Boolean
// i	int	uint32	3	Integer value
// f	float	float32	5	Float value
// s or S	string	lstring	6	Localized string
// c	char	char	1	Character
// h	char	char	2	Hex character?
// u	unsigned int	uint32	4	Unsigned integer value
// r	RGB	uint32	7	RGB value (alpha channel set to 0xFF)
// a	RGBA	uint32	8	RGBA value
// 9	Any value that's not one of the above.

#[derive(Debug)]
pub enum EGameSettingValue {
    Boolean(bool),
    Integer(i32),
    Float(f32),
    String(String),
    Char(char),
    HexChar(char),
    UnsignedInt(u32),
    RGB(u32),
    RGBA(u32),
    Unknown(u8, Vec<u8>), // Unknown type and data
}
