use crate::dev::*;

define_record3! {
    "iden": b"SNDR";
    "name": SoundDescriptor;
    "fields": [
        EditorId;
        Condition;
        b"SNAM", AlternateSound, FormId;
        b"ANAM", SoundFilePath, ESMString;
        b"ITME", MarkerEnd, EmptyParser;
        b"ITMS", MarkerStart, EmptyParser;
        b"LNAM", Values, u32; // TODO: bitfields
        b"GNAM", Category, FormId;
        b"BNAM", Data, SoundDescriptorData;
        b"CNAM", DescType, u32; // TODO: enum
        b"ONAM", OutputModel, FormId;
        b"FNAM", Unknown1, ESMString; // TODO: seems to be always 72 bytes and higher with no alignment
        b"DNAM", Descriptor, FormId;
        b"INTV", Unknown2, u32; // Always 4 bytes
        b"ITMC", ItemCount, u32; // TODO: verify type
    ]
}

/// The BNAM field depends on the descriptor type. Each form has its own size.
#[derive(Debug, PartialEq)]
pub enum SoundDescriptorData {
    Standard {
        frequency_shift: i8,
        frequency_variance: i8,
        priority: u8,
        db_variance: u8,
        /// Stored multiplied by 100
        static_attenuation: u16
    },
    /// Auto weapon descriptors point to a base descriptor instead
    BaseDescriptor(FormId)
}

impl Parse<&[u8]> for SoundDescriptorData {
    fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        let rest = &i[i.len()..];
        match *i {
            [shift, variance, priority, db_variance, a, b] => Ok((rest, Self::Standard {
                frequency_shift: shift as i8,
                frequency_variance: variance as i8,
                priority,
                db_variance,
                static_attenuation: u16::from_le_bytes([a, b])
            })),
            [a, b, c, d] => Ok((rest, Self::BaseDescriptor([a, b, c, d].into()))),
            _ => Err(nom::Err::Error(nom::error::Error::new(i, nom::error::ErrorKind::LengthValue)))
        }
    }
}
