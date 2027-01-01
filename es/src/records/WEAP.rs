use crate::dev::*;

define_record3! {
    "iden": b"WEAP";
    "name": Weapon;
    "fields": [
        EditorId;
        Description;
        Destructible;
        FullName;
        Keyword;
        ModelData;
        ObjectBounds;
        PickUpPutDown;
        PreviewTransform;
        VirtualMachineAdapter;


        b"EITM", ObjectEffect, FormId;
        b"MASE", MeleeAttackSpeed, u32; // TODO: enum?
        b"EAMT", EnchantmentAmount, u16;
        b"CRDT", CriticalData, WeaponCriticalData;
        b"APPR", AttachParentSlots, Vec<FormId>;
        b"BAMT", AlternateBlockMaterial, FormId;
        
        b"ETYP", EquipmentType, FormId;
        b"INAM", ImpactDataSet, FormId;
        b"STOP", EndMarker, EmptyParser;
        b"WAMD", AimModel, FormId;
        b"INRD", InstanceNaming, FormId;
        b"DAMA", DamageType, (FormId, u32); // Ref // ammount (may have multiple)
        b"FNAM", FeedbackData, WeaponFireData;
        b"BIDS", BlockImpactDataSet, FormId;
        b"WZMD", WeaponZoom, FormId;
        b"NNAM", EmbeddedMod, FormId;
        b"DNAM", Data, WeaponData;
        b"LNAM", NPCAddAmmoList, FormId;

        b"OBTS", ObjectTemplateItem, ObjectTemplate;
        b"OBTF", ObjectTemplateStart, EmptyParser;
        b"OBTE", ObjectTemplateCount, u32;

        b"MO4T", FirstPersonTextures, ModelTexture;
        b"MOD4", FirstPersonModelPath, ESMString;
        b"MO4S", FirstPersonMaterialSwap, ModelMaterialSwap;
        b"MO4C", FirstPersonColorSwap, ModelColorMap;
        b"MO4F", FirstPersonModelFlags, ModelFlags;

    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct WeaponCriticalData {
    pub damage_multiplier: f32,
    pub charge_bonus: f32,
    pub effect: FormId
}

#[derive(Debug, NomLE, PartialEq)]
pub struct WeaponFireData {
    pub animation_fire_seconds: f32,
    pub rumble_left_motor_strength: f32,
    pub rumble_right_motor_strength: f32,
    pub rumble_duration: f32,
    pub animation_reload_seconds: f32,
    pub bolt_animation_seconds: f32,
    pub sighted_transition_seconds: f32,
    pub projectile_count: u8,
    pub override_projectile: FormId,
    pub pattern: u32,
    pub rumble_period_ms: u32,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct WeaponData {
    pub ammo: FormId,
    pub speed: f32,
    pub reload_speed: f32,
    pub reach: f32,
    pub min_range: f32,
    pub max_range: f32,
    pub attack_delay: f32,
    pub unknown1: f32,
    pub out_of_range_damage_multiplier: f32,
    pub on_hit: u32,
    pub skill: FormId,
    pub resist: FormId,
    pub flags: u32,
    pub capacity: u16,
    pub animation_type: u8,
    pub secondary_damage: f32,
    pub weight: f32,
    pub value: u32,
    pub base_damage: u16,
    pub sound_level: u32,
    pub attack_sound: FormId,
    pub attack_2d_sound: FormId,
    pub attack_loop_sound: FormId,
    pub attack_fail_sound: FormId,
    pub idle_sound: FormId,
    pub equip_sound: FormId,
    pub unequip_sound: FormId,
    pub fast_equip_sound: FormId,
    pub accuracy_bonus: u8,
    pub animation_attack_seconds: f32,
    pub unknown2: u16,
    pub action_point_cost: f32,
    pub full_power_seconds: f32,
    pub min_power_per_shot: f32,
    pub stagger: u32,
    pub unknown3: [u8; 4],
}
