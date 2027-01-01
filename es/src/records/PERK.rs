use crate::dev::*;

define_record3! {
    "iden": b"PERK";
    "name": Perk;
    "fields": [
        b"EPFB", EffectPerkEntryId, u16;
        EditorId;
        VirtualMachineAdapter;
        FullName;
        Description;
        Condition;
        b"SNAM", Sound, FormId;
        b"FNAM", FlashFilePath, ESMString;
        b"DATA", Data, PerkData;
        b"NNAM", NextPerk, FormId;

        b"PRKF", EffectEnd, EmptyParser;
        b"PRKE", EffectHeader, PerkEffectHeader;
        b"PRKC", EffectRunOnIndex, u8;

        b"EPFT", EffectFlags, u8; // TODO: bitflags
        b"EPFD", EffectData, RawBytes;
        b"EPF2", EffectButtonLabel, LocalizedString;
        b"EPF3", EffectScriptFlags, u16; // TODO: bitflags

    ]
}




#[derive(Debug, NomLE, PartialEq, Eq)]
pub struct PerkEffectHeader {
    pub type_: u8, // TODO: enum
    pub rank: u8,
    pub priority: u8
}

/// The DATA field holds something different depending on where it appears.
/// Each form has its own size.
#[derive(Debug, PartialEq)]
pub enum PerkData {
    /// After the perk's own fields
    Perk { is_trait: u8, level: u8, rank_count: u8, playable: u8, hidden: u8 },
    /// After a quest effect header
    Quest { quest: FormId, stage: u16 },
    /// After an ability effect header
    Ability(FormId),
    /// After an entry point effect header
    EntryPoint { entry_point: u8, function: u8, condition_tab_count: u8 }
}

impl Parse<&[u8]> for PerkData {
    fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        let rest = &i[i.len()..];
        match *i {
            [is_trait, level, rank_count, playable, hidden] => Ok((rest, Self::Perk { is_trait, level, rank_count, playable, hidden })),
            [a, b, c, d, e, f] => Ok((rest, Self::Quest { quest: [a, b, c, d].into(), stage: u16::from_le_bytes([e, f]) })),
            [a, b, c, d] => Ok((rest, Self::Ability([a, b, c, d].into()))),
            [entry_point, function, condition_tab_count] => Ok((rest, Self::EntryPoint { entry_point, function, condition_tab_count })),
            _ => Err(nom::Err::Error(nom::error::Error::new(i, nom::error::ErrorKind::LengthValue)))
        }
    }
}
