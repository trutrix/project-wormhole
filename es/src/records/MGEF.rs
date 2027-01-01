use crate::dev::*;

define_record3! {
    "iden": b"MGEF";
    "name": MagicEffect;
    "fields": [
        EditorId;
        Keyword;
        FullName;
        VirtualMachineAdapter;
        Condition;
        b"DATA", Data, MagicEffectData;
        b"DNAM", ItemDescription, LocalizedString;
        b"SNDD", Sounds, Vec<(u32, FormId)>;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct MagicEffectData {
    pub flags: u32,
    pub base_cost: f32,
    pub associated_item: FormId,
    pub magic_skill: u32,
    pub resist_value: FormId,
    pub counter_effect_count: u16,
    pub unused: u16,
    pub casting_light: FormId,
    pub taper_weight: f32,
    pub hit_shader: FormId,
    pub enchant_shader: FormId,
    pub minimum_skill_level: u32,
    pub spellmaking_area: u32,
    pub casting_time: f32,
    pub taper_curve: f32,
    pub taper_duration: f32,
    pub second_actor_value_weight: f32,
    pub archetype: u32,
    pub actor_value: FormId,
    pub projectile: FormId,
    pub explosion: FormId,
    pub casting_type: u32,
    pub delivery: u32,
    pub second_actor_value: FormId,
    pub casting_art: FormId,
    pub hit_effect_art: FormId,
    pub impact_data: FormId,
    pub skill_usage_multiplier: f32,
    pub dual_casting_art: FormId,
    pub dual_casting_scale: f32,
    pub enchant_art: FormId,
    pub hit_visuals: FormId,
    pub enchant_visuals: FormId,
    pub equip_ability: FormId,
    pub image_space_modifier: FormId,
    pub perk: FormId,
    pub casting_sound_level: u32,
    pub script_ai_score: f32,
    pub script_ai_delay: f32,
}
