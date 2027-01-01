use project_wormhole_ba2::dev::{Bool, Bounds, MaxRef};
use project_wormhole_shared::glam::{self, Vec3};

use super::dev::*;



pub enum NifBlock {
    BSBehaviorGraphExtraData(BSBehaviorGraphExtraData),
    BSBlastNode(BSBlastNode),
    BSBoneLODExtraData(BSBoneLODExtraData),
    BSBound(BSBound),
    BSClothExtraData(BSClothExtraData),
    BSConnectPointChildren(BSConnectPointChildren),
    BSConnectPointParents(BSConnectPointParents),
    BSDamageStage(BSDamageStage),
    BSEffectShaderProperty(BSEffectShaderProperty),
    BSEffectShaderPropertyColorController(BSEffectShaderPropertyColorController),
    BSEffectShaderPropertyFloatController(BSEffectShaderPropertyFloatController),
    BSEyeCenterExtraData(BSEyeCenterExtraData),
    BSFrustumFOVController(BSFrustumFOVController),
    BSFurnitureMarkerNode(BSFurnitureMarkerNode),
    BSLagBoneController(BSLagBoneController),
    BSLeafAnimNode(BSLeafAnimNode),
    BSLightingShaderProperty(BSLightingShaderProperty),
    BSLightingShaderPropertyColorController(BSLightingShaderPropertyColorController),
    BSLightingShaderPropertyFloatController(BSLightingShaderPropertyFloatController),
    BSMasterParticleSystem(BSMasterParticleSystem),
    BSMeshLODTriShape(BSMeshLODTriShape),
    BSMultiBound(BSMultiBound),
    BSMultiBoundAABB(BSMultiBoundAABB),
    BSMultiBoundNode(BSMultiBoundNode),
    BSMultiBoundOBB(BSMultiBoundOBB),
    BSNiAlphaPropertyTestRefController(BSNiAlphaPropertyTestRefController),
    BSOrderedNode(BSOrderedNode),
    BSPSysInheritVelocityModifier(BSPSysInheritVelocityModifier),
    BSPSysLODModifier(BSPSysLODModifier),
    BSPSysMultiTargetEmitterCtlr(BSPSysMultiTargetEmitterCtlr),
    BSPSysRecycleBoundModifier(BSPSysRecycleBoundModifier),
    BSPSysScaleModifier(BSPSysScaleModifier),
    BSPSysSimpleColorModifier(BSPSysSimpleColorModifier),
    BSPSysSubTexModifier(BSPSysSubTexModifier),
    BSParentVelocityModifier(BSParentVelocityModifier),
    BSPositionData(BSPositionData),
    BSProceduralLightningController(BSProceduralLightningController),
    BSShaderTextureSet(BSShaderTextureSet),
    BSSkinBoneData(BSSkinBoneData),
    BSSkinInstance(BSSkinInstance),
    BSSkyShaderProperty(BSSkyShaderProperty),
    BSSubIndexTriShape(BSSubIndexTriShape),
    BSTreeNode(BSTreeNode),
    BSTriShape(BSTriShape),
    BSValueNode(BSValueNode),
    BSWaterShaderProperty(BSWaterShaderProperty),
    BSWindModifier(BSWindModifier),
    BSXFlags(BSXFlags),
    NiAlphaProperty(NiAlphaProperty),
    NiBillboardNode(NiBillboardNode),
    NiBinaryExtraData(NiBinaryExtraData),
    NiBlendBoolInterpolator(NiBlendBoolInterpolator),
    NiBlendFloatInterpolator(NiBlendFloatInterpolator),
    NiBlendPoint3Interpolator(NiBlendPoint3Interpolator),
    NiBoolData(NiBoolData),
    NiBoolInterpolator(NiBoolInterpolator),
    NiBoolTimelineInterpolator(NiBoolTimelineInterpolator),
    NiCamera(NiCamera),
    NiControllerManager(NiControllerManager),
    NiControllerSequence(NiControllerSequence),
    NiDefaultAVObjectPalette(NiDefaultAVObjectPalette),
    NiExtraData(NiExtraData),
    NiFloatData(NiFloatData),
    NiFloatInterpolator(NiFloatInterpolator),
    NiLightColorController(NiLightColorController),
    NiLightDimmerController(NiLightDimmerController),
    NiLightRadiusController(NiLightRadiusController),
    NiMultiTargetTransformController(NiMultiTargetTransformController),
    NiNode(NiNode),
    NiPSysAgeDeathModifier(NiPSysAgeDeathModifier),
    NiPSysBombModifier(NiPSysBombModifier),
    NiPSysBoundUpdateModifier(NiPSysBoundUpdateModifier),
    NiPSysBoxEmitter(NiPSysBoxEmitter),
    NiPSysColliderManager(NiPSysColliderManager),
    NiPSysCylinderEmitter(NiPSysCylinderEmitter),
    NiPSysData(NiPSysData),
    NiPSysDragModifier(NiPSysDragModifier),
    NiPSysEmitterCtlr(NiPSysEmitterCtlr),
    NiPSysEmitterDeclinationCtlr(NiPSysEmitterDeclinationCtlr),
    NiPSysEmitterDeclinationVarCtlr(NiPSysEmitterDeclinationVarCtlr),
    NiPSysEmitterInitialRadiusCtlr(NiPSysEmitterInitialRadiusCtlr),
    NiPSysEmitterLifeSpanCtlr(NiPSysEmitterLifeSpanCtlr),
    NiPSysEmitterPlanarAngleCtlr(NiPSysEmitterPlanarAngleCtlr),
    NiPSysEmitterSpeedCtlr(NiPSysEmitterSpeedCtlr),
    NiPSysGravityModifier(NiPSysGravityModifier),
    NiPSysGravityStrengthCtlr(NiPSysGravityStrengthCtlr),
    NiPSysInitialRotSpeedCtlr(NiPSysInitialRotSpeedCtlr),
    NiPSysInitialRotSpeedVarCtlr(NiPSysInitialRotSpeedVarCtlr),
    NiPSysMeshEmitter(NiPSysMeshEmitter),
    NiPSysModifierActiveCtlr(NiPSysModifierActiveCtlr),
    NiPSysPlanarCollider(NiPSysPlanarCollider),
    NiPSysPositionModifier(NiPSysPositionModifier),
    NiPSysRotationModifier(NiPSysRotationModifier),
    NiPSysSpawnModifier(NiPSysSpawnModifier),
    NiPSysSphereEmitter(NiPSysSphereEmitter),
    NiPSysSphericalCollider(NiPSysSphericalCollider),
    NiPSysUpdateCtlr(NiPSysUpdateCtlr),
    NiParticleSystem(NiParticleSystem),
    NiPathInterpolator(NiPathInterpolator),
    NiPoint3Interpolator(NiPoint3Interpolator),
    NiPointLight(NiPointLight),
    NiPosData(NiPosData),
    NiStringExtraData(NiStringExtraData),
    NiStringsExtraData(NiStringsExtraData),
    NiSwitchNode(NiSwitchNode),
    NiTextKeyExtraData(NiTextKeyExtraData),
    NiTransformController(NiTransformController),
    NiTransformData(NiTransformData),
    NiTransformInterpolator(NiTransformInterpolator),
    NiVisController(NiVisController),
    BHKNPCollisionObject(BHKNPCollisionObject),
    BHKPhysicsSystem(BHKPhysicsSystem),
    BHKRagdollSystem(BHKRagdollSystem),
    /// A block with no definition, or one that did not match it
    Unhandled { block_type: String, data: Vec<u8> }
}
impl std::fmt::Debug for NifBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NifBlock::BSBehaviorGraphExtraData(_) => write!(f, "BSBehaviorGraphExtraData"),
            NifBlock::BSBlastNode(_) => write!(f, "BSBlastNode"),
            NifBlock::BSBoneLODExtraData(_) => write!(f, "BSBoneLODExtraData"),
            NifBlock::BSBound(_) => write!(f, "BSBound"),
            NifBlock::BSClothExtraData(_) => write!(f, "BSClothExtraData"),
            NifBlock::BSConnectPointChildren(_) => write!(f, "BSConnectPointChildren"),
            NifBlock::BSConnectPointParents(_) => write!(f, "BSConnectPointParents"),
            NifBlock::BSDamageStage(_) => write!(f, "BSDamageStage"),
            NifBlock::BSEffectShaderProperty(_) => write!(f, "BSEffectShaderProperty"),
            NifBlock::BSEffectShaderPropertyColorController(_) => write!(f, "BSEffectShaderPropertyColorController"),
            NifBlock::BSEffectShaderPropertyFloatController(_) => write!(f, "BSEffectShaderPropertyFloatController"),
            NifBlock::BSEyeCenterExtraData(_) => write!(f, "BSEyeCenterExtraData"),
            NifBlock::BSFrustumFOVController(_) => write!(f, "BSFrustumFOVController"),
            NifBlock::BSFurnitureMarkerNode(_) => write!(f, "BSFurnitureMarkerNode"),
            NifBlock::BSLagBoneController(_) => write!(f, "BSLagBoneController"),
            NifBlock::BSLeafAnimNode(_) => write!(f, "BSLeafAnimNode"),
            NifBlock::BSLightingShaderProperty(_) => write!(f, "BSLightingShaderProperty"),
            NifBlock::BSLightingShaderPropertyColorController(_) => write!(f, "BSLightingShaderPropertyColorController"),
            NifBlock::BSLightingShaderPropertyFloatController(_) => write!(f, "BSLightingShaderPropertyFloatController"),
            NifBlock::BSMasterParticleSystem(_) => write!(f, "BSMasterParticleSystem"),
            NifBlock::BSMeshLODTriShape(_) => write!(f, "BSMeshLODTriShape"),
            NifBlock::BSMultiBound(_) => write!(f, "BSMultiBound"),
            NifBlock::BSMultiBoundAABB(_) => write!(f, "BSMultiBoundAABB"),
            NifBlock::BSMultiBoundNode(_) => write!(f, "BSMultiBoundNode"),
            NifBlock::BSMultiBoundOBB(_) => write!(f, "BSMultiBoundOBB"),
            NifBlock::BSNiAlphaPropertyTestRefController(_) => write!(f, "BSNiAlphaPropertyTestRefController"),
            NifBlock::BSOrderedNode(_) => write!(f, "BSOrderedNode"),
            NifBlock::BSPSysInheritVelocityModifier(_) => write!(f, "BSPSysInheritVelocityModifier"),
            NifBlock::BSPSysLODModifier(_) => write!(f, "BSPSysLODModifier"),
            NifBlock::BSPSysMultiTargetEmitterCtlr(_) => write!(f, "BSPSysMultiTargetEmitterCtlr"),
            NifBlock::BSPSysRecycleBoundModifier(_) => write!(f, "BSPSysRecycleBoundModifier"),
            NifBlock::BSPSysScaleModifier(_) => write!(f, "BSPSysScaleModifier"),
            NifBlock::BSPSysSimpleColorModifier(_) => write!(f, "BSPSysSimpleColorModifier"),
            NifBlock::BSPSysSubTexModifier(_) => write!(f, "BSPSysSubTexModifier"),
            NifBlock::BSParentVelocityModifier(_) => write!(f, "BSParentVelocityModifier"),
            NifBlock::BSPositionData(_) => write!(f, "BSPositionData"),
            NifBlock::BSProceduralLightningController(_) => write!(f, "BSProceduralLightningController"),
            NifBlock::BSShaderTextureSet(_) => write!(f, "BSShaderTextureSet"),
            NifBlock::BSSkinBoneData(_) => write!(f, "BSSkinBoneData"),
            NifBlock::BSSkinInstance(_) => write!(f, "BSSkinInstance"),
            NifBlock::BSSkyShaderProperty(_) => write!(f, "BSSkyShaderProperty"),
            NifBlock::BSSubIndexTriShape(_) => write!(f, "BSSubIndexTriShape"),
            NifBlock::BSTreeNode(_) => write!(f, "BSTreeNode"),
            NifBlock::BSTriShape(_) => write!(f, "BSTriShape"),
            NifBlock::BSValueNode(_) => write!(f, "BSValueNode"),
            NifBlock::BSWaterShaderProperty(_) => write!(f, "BSWaterShaderProperty"),
            NifBlock::BSWindModifier(_) => write!(f, "BSWindModifier"),
            NifBlock::BSXFlags(_) => write!(f, "BSXFlags"),
            NifBlock::NiAlphaProperty(_) => write!(f, "NiAlphaProperty"),
            NifBlock::NiBillboardNode(_) => write!(f, "NiBillboardNode"),
            NifBlock::NiBinaryExtraData(_) => write!(f, "NiBinaryExtraData"),
            NifBlock::NiBlendBoolInterpolator(_) => write!(f, "NiBlendBoolInterpolator"),
            NifBlock::NiBlendFloatInterpolator(_) => write!(f, "NiBlendFloatInterpolator"),
            NifBlock::NiBlendPoint3Interpolator(_) => write!(f, "NiBlendPoint3Interpolator"),
            NifBlock::NiBoolData(_) => write!(f, "NiBoolData"),
            NifBlock::NiBoolInterpolator(_) => write!(f, "NiBoolInterpolator"),
            NifBlock::NiBoolTimelineInterpolator(_) => write!(f, "NiBoolTimelineInterpolator"),
            NifBlock::NiCamera(_) => write!(f, "NiCamera"),
            NifBlock::NiControllerManager(_) => write!(f, "NiControllerManager"),
            NifBlock::NiControllerSequence(_) => write!(f, "NiControllerSequence"),
            NifBlock::NiDefaultAVObjectPalette(_) => write!(f, "NiDefaultAVObjectPalette"),
            NifBlock::NiExtraData(_) => write!(f, "NiExtraData"),
            NifBlock::NiFloatData(_) => write!(f, "NiFloatData"),
            NifBlock::NiFloatInterpolator(_) => write!(f, "NiFloatInterpolator"),
            NifBlock::NiLightColorController(_) => write!(f, "NiLightColorController"),
            NifBlock::NiLightDimmerController(_) => write!(f, "NiLightDimmerController"),
            NifBlock::NiLightRadiusController(_) => write!(f, "NiLightRadiusController"),
            NifBlock::NiMultiTargetTransformController(_) => write!(f, "NiMultiTargetTransformController"),
            NifBlock::NiNode(_) => write!(f, "NiNode"),
            NifBlock::NiPSysAgeDeathModifier(_) => write!(f, "NiPSysAgeDeathModifier"),
            NifBlock::NiPSysBombModifier(_) => write!(f, "NiPSysBombModifier"),
            NifBlock::NiPSysBoundUpdateModifier(_) => write!(f, "NiPSysBoundUpdateModifier"),
            NifBlock::NiPSysBoxEmitter(_) => write!(f, "NiPSysBoxEmitter"),
            NifBlock::NiPSysColliderManager(_) => write!(f, "NiPSysColliderManager"),
            NifBlock::NiPSysCylinderEmitter(_) => write!(f, "NiPSysCylinderEmitter"),
            NifBlock::NiPSysData(_) => write!(f, "NiPSysData"),
            NifBlock::NiPSysDragModifier(_) => write!(f, "NiPSysDragModifier"),
            NifBlock::NiPSysEmitterCtlr(_) => write!(f, "NiPSysEmitterCtlr"),
            NifBlock::NiPSysEmitterDeclinationCtlr(_) => write!(f, "NiPSysEmitterDeclinationCtlr"),
            NifBlock::NiPSysEmitterDeclinationVarCtlr(_) => write!(f, "NiPSysEmitterDeclinationVarCtlr"),
            NifBlock::NiPSysEmitterInitialRadiusCtlr(_) => write!(f, "NiPSysEmitterInitialRadiusCtlr"),
            NifBlock::NiPSysEmitterLifeSpanCtlr(_) => write!(f, "NiPSysEmitterLifeSpanCtlr"),
            NifBlock::NiPSysEmitterPlanarAngleCtlr(_) => write!(f, "NiPSysEmitterPlanarAngleCtlr"),
            NifBlock::NiPSysEmitterSpeedCtlr(_) => write!(f, "NiPSysEmitterSpeedCtlr"),
            NifBlock::NiPSysGravityModifier(_) => write!(f, "NiPSysGravityModifier"),
            NifBlock::NiPSysGravityStrengthCtlr(_) => write!(f, "NiPSysGravityStrengthCtlr"),
            NifBlock::NiPSysInitialRotSpeedCtlr(_) => write!(f, "NiPSysInitialRotSpeedCtlr"),
            NifBlock::NiPSysInitialRotSpeedVarCtlr(_) => write!(f, "NiPSysInitialRotSpeedVarCtlr"),
            NifBlock::NiPSysMeshEmitter(_) => write!(f, "NiPSysMeshEmitter"),
            NifBlock::NiPSysModifierActiveCtlr(_) => write!(f, "NiPSysModifierActiveCtlr"),
            NifBlock::NiPSysPlanarCollider(_) => write!(f, "NiPSysPlanarCollider"),
            NifBlock::NiPSysPositionModifier(_) => write!(f, "NiPSysPositionModifier"),
            NifBlock::NiPSysRotationModifier(_) => write!(f, "NiPSysRotationModifier"),
            NifBlock::NiPSysSpawnModifier(_) => write!(f, "NiPSysSpawnModifier"),
            NifBlock::NiPSysSphereEmitter(_) => write!(f, "NiPSysSphereEmitter"),
            NifBlock::NiPSysSphericalCollider(_) => write!(f, "NiPSysSphericalCollider"),
            NifBlock::NiPSysUpdateCtlr(_) => write!(f, "NiPSysUpdateCtlr"),
            NifBlock::NiParticleSystem(_) => write!(f, "NiParticleSystem"),
            NifBlock::NiPathInterpolator(_) => write!(f, "NiPathInterpolator"),
            NifBlock::NiPoint3Interpolator(_) => write!(f, "NiPoint3Interpolator"),
            NifBlock::NiPointLight(_) => write!(f, "NiPointLight"),
            NifBlock::NiPosData(_) => write!(f, "NiPosData"),
            NifBlock::NiStringExtraData(_) => write!(f, "NiStringExtraData"),
            NifBlock::NiStringsExtraData(_) => write!(f, "NiStringsExtraData"),
            NifBlock::NiSwitchNode(_) => write!(f, "NiSwitchNode"),
            NifBlock::NiTextKeyExtraData(_) => write!(f, "NiTextKeyExtraData"),
            NifBlock::NiTransformController(_) => write!(f, "NiTransformController"),
            NifBlock::NiTransformData(_) => write!(f, "NiTransformData"),
            NifBlock::NiTransformInterpolator(_) => write!(f, "NiTransformInterpolator"),
            NifBlock::NiVisController(_) => write!(f, "NiVisController"),
            NifBlock::BHKNPCollisionObject(_) => write!(f, "BHKNPCollisionObject"),
            NifBlock::BHKPhysicsSystem(_) => write!(f, "BHKPhysicsSystem"),
            NifBlock::BHKRagdollSystem(_) => write!(f, "BHKRagdollSystem"),
            NifBlock::Unhandled { block_type, data } => write!(f, "Unhandled({}, {} bytes)", block_type, data.len()),
        }
    }
}


/// Parse a whole block, and warn if its definition does not cover all of it
fn parse_block<'a, T: Parse<&'a [u8]>>(i: &'a [u8], block_type: &str) -> IResult<&'a [u8], T> {
    let (i, block) = T::parse_le(i)?;
    if !i.is_empty() {
        warn!("{} bytes left over after parsing {}", i.len(), block_type);
    }
    Ok((i, block))
}

impl NifBlock {
    /// Never fails: a block that is unknown or does not match its definition becomes
    /// [NifBlock::Unhandled], so the rest of the file can still be used.
    pub fn parse(i: &[u8], block_type: String) -> IResult<&[u8], Self> {
        match Self::parse_known(i, &block_type) {
            Some(Ok(result)) => Ok(result),
            Some(Err(_)) => {
                warn!("Could not parse {} ({} bytes)", block_type, i.len());
                Ok((&i[i.len()..], NifBlock::Unhandled { block_type, data: i.to_vec() }))
            }
            None => Ok((&i[i.len()..], NifBlock::Unhandled { block_type, data: i.to_vec() }))
        }
    }

    /// If there is a definition for this type of block
    pub fn is_defined(block_type: &str) -> bool {
        Self::parse_known(&[], block_type).is_some()
    }

    fn parse_known<'a>(i: &'a [u8], block_type: &str) -> Option<IResult<&'a [u8], Self>> {
        Some(match block_type {
            // These all have the same layout. The header still has the exact type.
            "NiNode" | "BSFadeNode" | "BSLeafAnimNode" | "BSFaceGenNiNode" => parse_block::<NiNode>(i, block_type).map(|(i, block)| (i, NifBlock::NiNode(block))),
            "BSTriShape" => parse_block::<BSTriShape>(i, block_type).map(|(i, block)| (i, NifBlock::BSTriShape(block))),
            "BSSubIndexTriShape" => parse_block::<BSSubIndexTriShape>(i, block_type).map(|(i, block)| (i, NifBlock::BSSubIndexTriShape(block))),
            "BSShaderTextureSet" => parse_block::<BSShaderTextureSet>(i, block_type).map(|(i, block)| (i, NifBlock::BSShaderTextureSet(block))),
            "NiDefaultAVObjectPalette" => parse_block::<NiDefaultAVObjectPalette>(i, block_type).map(|(i, block)| (i, NifBlock::NiDefaultAVObjectPalette(block))),
            "BSXFlags" => parse_block::<BSXFlags>(i, block_type).map(|(i, block)| (i, NifBlock::BSXFlags(block))),
            "BSBehaviorGraphExtraData" => parse_block::<BSBehaviorGraphExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::BSBehaviorGraphExtraData(block))),
            "NiControllerManager" => parse_block::<NiControllerManager>(i, block_type).map(|(i, block)| (i, NifBlock::NiControllerManager(block))),
            "NiMultiTargetTransformController" => parse_block::<NiMultiTargetTransformController>(i, block_type).map(|(i, block)| (i, NifBlock::NiMultiTargetTransformController(block))),
            "NiControllerSequence" => parse_block::<NiControllerSequence>(i, block_type).map(|(i, block)| (i, NifBlock::NiControllerSequence(block))),
            "NiFloatInterpolator" => parse_block::<NiFloatInterpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiFloatInterpolator(block))),
            "NiFloatData" => parse_block::<NiFloatData>(i, block_type).map(|(i, block)| (i, NifBlock::NiFloatData(block))),
            "BSLightingShaderPropertyFloatController" => parse_block::<BSLightingShaderPropertyFloatController>(i, block_type).map(|(i, block)| (i, NifBlock::BSLightingShaderPropertyFloatController(block))),
            "NiBlendFloatInterpolator" => parse_block::<NiBlendFloatInterpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiBlendFloatInterpolator(block))),
            "NiTextKeyExtraData" => parse_block::<NiTextKeyExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::NiTextKeyExtraData(block))),
            "BSLightingShaderProperty" => parse_block::<BSLightingShaderProperty>(i, block_type).map(|(i, block)| (i, NifBlock::BSLightingShaderProperty(block))),
            "BSEffectShaderProperty" => parse_block::<BSEffectShaderProperty>(i, block_type).map(|(i, block)| (i, NifBlock::BSEffectShaderProperty(block))),
            "BSSkin::Instance" => parse_block::<BSSkinInstance>(i, block_type).map(|(i, block)| (i, NifBlock::BSSkinInstance(block))),
            "BSSkin::BoneData" => parse_block::<BSSkinBoneData>(i, block_type).map(|(i, block)| (i, NifBlock::BSSkinBoneData(block))),
            "NiAlphaProperty" => parse_block::<NiAlphaProperty>(i, block_type).map(|(i, block)| (i, NifBlock::NiAlphaProperty(block))),
            "BSClothExtraData" => parse_block::<BSClothExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::BSClothExtraData(block))),
            "NiBinaryExtraData" => parse_block::<NiBinaryExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::NiBinaryExtraData(block))),
            "NiStringExtraData" => parse_block::<NiStringExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::NiStringExtraData(block))),
            "NiStringsExtraData" => parse_block::<NiStringsExtraData>(i, block_type).map(|(i, block)| (i, NifBlock::NiStringsExtraData(block))),
            "BSBound" => parse_block::<BSBound>(i, block_type).map(|(i, block)| (i, NifBlock::BSBound(block))),
            "BSMultiBound" => parse_block::<BSMultiBound>(i, block_type).map(|(i, block)| (i, NifBlock::BSMultiBound(block))),
            "BSMultiBoundAABB" => parse_block::<BSMultiBoundAABB>(i, block_type).map(|(i, block)| (i, NifBlock::BSMultiBoundAABB(block))),
            "BSMultiBoundOBB" => parse_block::<BSMultiBoundOBB>(i, block_type).map(|(i, block)| (i, NifBlock::BSMultiBoundOBB(block))),
            "BSMultiBoundNode" => parse_block::<BSMultiBoundNode>(i, block_type).map(|(i, block)| (i, NifBlock::BSMultiBoundNode(block))),
            "BSOrderedNode" => parse_block::<BSOrderedNode>(i, block_type).map(|(i, block)| (i, NifBlock::BSOrderedNode(block))),
            "BSValueNode" => parse_block::<BSValueNode>(i, block_type).map(|(i, block)| (i, NifBlock::BSValueNode(block))),
            "NiBillboardNode" => parse_block::<NiBillboardNode>(i, block_type).map(|(i, block)| (i, NifBlock::NiBillboardNode(block))),
            "NiSwitchNode" => parse_block::<NiSwitchNode>(i, block_type).map(|(i, block)| (i, NifBlock::NiSwitchNode(block))),
            "BSMeshLODTriShape" => parse_block::<BSMeshLODTriShape>(i, block_type).map(|(i, block)| (i, NifBlock::BSMeshLODTriShape(block))),
            "NiPoint3Interpolator" => parse_block::<NiPoint3Interpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiPoint3Interpolator(block))),
            "NiBoolInterpolator" => parse_block::<NiBoolInterpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiBoolInterpolator(block))),
            "NiBoolTimelineInterpolator" => parse_block::<NiBoolTimelineInterpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiBoolTimelineInterpolator(block))),
            "NiTransformInterpolator" => parse_block::<NiTransformInterpolator>(i, block_type).map(|(i, block)| (i, NifBlock::NiTransformInterpolator(block))),
            "NiTransformController" => parse_block::<NiTransformController>(i, block_type).map(|(i, block)| (i, NifBlock::NiTransformController(block))),
            "NiVisController" => parse_block::<NiVisController>(i, block_type).map(|(i, block)| (i, NifBlock::NiVisController(block))),
            "BSLightingShaderPropertyColorController" => parse_block::<BSLightingShaderPropertyColorController>(i, block_type).map(|(i, block)| (i, NifBlock::BSLightingShaderPropertyColorController(block))),
            "BSEffectShaderPropertyColorController" => parse_block::<BSEffectShaderPropertyColorController>(i, block_type).map(|(i, block)| (i, NifBlock::BSEffectShaderPropertyColorController(block))),
            "BSConnectPoint::Children" => parse_block::<BSConnectPointChildren>(i, block_type).map(|(i, block)| (i, NifBlock::BSConnectPointChildren(block))),
            "BSConnectPoint::Parents" => parse_block::<BSConnectPointParents>(i, block_type).map(|(i, block)| (i, NifBlock::BSConnectPointParents(block))),
            "bhkNPCollisionObject" => parse_block::<BHKNPCollisionObject>(i, block_type).map(|(i, block)| (i, NifBlock::BHKNPCollisionObject(block))),
            "bhkPhysicsSystem" => parse_block::<BHKPhysicsSystem>(i, block_type).map(|(i, block)| (i, NifBlock::BHKPhysicsSystem(block))),
            "bhkRagdollSystem" => parse_block::<BHKRagdollSystem>(i, block_type).map(|(i, block)| (i, NifBlock::BHKRagdollSystem(block))),
            "BSEffectShaderPropertyFloatController" => parse_block::<BSEffectShaderPropertyFloatController>(i, block_type).map(|(i, block)| (i, NifBlock::BSEffectShaderPropertyFloatController(block))),
            _ => return None
        })
    }

    pub fn as_node(&self) -> Result<&NiNode, String> {
        match self {
            NifBlock::NiNode(node) => Ok(node),
            _ => Err("Block is not a NiNode".to_string())
        }
    }
}






#[derive(Debug, NomLE)]
pub struct BSBehaviorGraphExtraData {
    pub name: u32,
    pub behaviour_graph_file: u32,
    pub controls_base_skeleton: u8
}
#[derive(Debug)]
pub struct BSBlastNode {
    // TODO
}
#[derive(Debug)]
pub struct BSBoneLODExtraData {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSBound {
    pub name: u32,
    pub center: BSVec3,
    pub dimensions: BSVec3,
}
#[derive(Debug, NomLE)]
pub struct BSClothExtraData {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub data: Vec<u8>,
}
#[derive(Debug, NomLE)]
pub struct BSConnectPointChildren {
    pub name: u32,
    pub skinned: u8,
    #[nom(LengthCount = "le_u32")]
    pub points: Vec<SizedString32>,
}
#[derive(Debug, NomLE)]
pub struct BSConnectPointParents {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub points: Vec<ConnectPoint>,
}
#[derive(Debug)]
pub struct BSDamageStage {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSEffectShaderProperty {
    pub parent: NiObjectNET,
    pub shader_flags_1: Fallout4ShaderPropertyFlags1,
    pub shader_flags_2: Fallout4ShaderPropertyFlags2,
    pub uv_offset: BSVec2,
    pub uv_scale: BSVec2,
    pub source_texture: SizedString32,
    pub texture_clamp_mode: u8,
    pub lighting_influence: u8,
    pub env_map_min_lod: u8,
    pub unused_byte: u8,
    pub falloff_start_angle: f32,
    pub falloff_stop_angle: f32,
    pub falloff_start_opacity: f32,
    pub falloff_stop_opacity: f32,
    pub base_color: BSVec4,
    pub base_color_scale: f32,
    pub soft_falloff_depth: f32,
    pub greyscale_texture: SizedString32,
    pub env_map_texture: SizedString32,
    pub normal_texture: SizedString32,
    pub env_mask_texture: SizedString32,
    pub environment_map_scale: f32,
}

#[derive(Debug, NomLE)]
pub struct BSEffectShaderPropertyColorController {
    pub parent: NiSingleInterpController,
    pub controlled_color: u32,
}

#[derive(Debug)]
pub struct BSEyeCenterExtraData {
    // TODO
}
#[derive(Debug)]
pub struct BSFrustumFOVController {
    // TODO
}
#[derive(Debug)]
pub struct BSFurnitureMarkerNode {
    // TODO
}
#[derive(Debug)]
pub struct BSLagBoneController {
    // TODO
}
#[derive(Debug)]
pub struct BSLeafAnimNode {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSLightingShaderProperty {
    pub shader_type: u32,
    pub ni_shader_property: NiProperty,
    pub shader_flags_1: Fallout4ShaderPropertyFlags1,
    pub shader_flags_2: Fallout4ShaderPropertyFlags2,
    pub uv_offset: BSVec2,
    pub uv_scale: BSVec2,
    pub texture_set: u32,
    pub emissive_color: BSVec3,
    pub emissive_multiple: f32,
    pub root_material: u32,
    pub texture_clamp_mode: TexClampMode,
    pub alpha: f32,
    pub refraction_strength: f32,
    pub smoothness: f32,
    pub specular_color: BSVec3,
    pub specular_strength: f32,
    pub subsurface_rolloff: f32,
    pub rimlight_power: f32,
    pub grayscale_to_palette_scale: f32,
    pub fresnel_power: f32,
    pub wetness: BSSPWetnessParams
}

#[derive(Debug, NomLE)]
pub struct BSSPWetnessParams {
    pub spec_scale: f32,
    pub spec_power: f32,
    pub min_var: f32,
    pub env_map_scale: f32,
    pub fresnel_power: f32,
    pub metalness: f32,
    pub unknown_1: f32
}

#[derive(Debug, NomLE)]
pub struct Fallout4ShaderPropertyFlags1 {
    pub raw_flags: u32,
}


#[derive(Debug, NomLE)]
pub struct Fallout4ShaderPropertyFlags2 {
    pub raw_flags: u32
}

#[derive(Debug, NomLE)]
pub struct BSLightingShaderPropertyColorController {
    pub parent: NiSingleInterpController,
    pub controlled_color: u32,
}
#[derive(Debug, NomLE)]
pub struct BSLightingShaderPropertyFloatController {
    pub parent: NiFloatInterpController,
    pub controlled_variable: LightingShaderControlledFloat
}
#[derive(Debug)]
pub struct BSMasterParticleSystem {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSMeshLODTriShape {
    pub bs_tri_shape: BSTriShape,
    pub lod0_size: u32,
    pub lod1_size: u32,
    pub lod2_size: u32,
}
#[derive(Debug, NomLE)]
pub struct BSMultiBound {
    pub data: u32,
}
#[derive(Debug, NomLE)]
pub struct BSMultiBoundAABB {
    pub position: BSVec3,
    pub extent: BSVec3,
}
#[derive(Debug, NomLE)]
pub struct BSMultiBoundNode {
    pub node: NiNode,
    pub multi_bound: u32,
    pub culling_mode: u32,
}
#[derive(Debug, NomLE)]
pub struct BSMultiBoundOBB {
    pub center: BSVec3,
    pub size: BSVec3,
    pub rotation: BSMatrix3,
}
#[derive(Debug)]
pub struct BSNiAlphaPropertyTestRefController {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSOrderedNode {
    pub node: NiNode,
    pub alpha_sort_bound: BSVec4,
    pub static_bound: u8,
}
#[derive(Debug)]
pub struct BSPSysInheritVelocityModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysLODModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysMultiTargetEmitterCtlr {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysRecycleBoundModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysScaleModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysSimpleColorModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPSysSubTexModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSParentVelocityModifier {
    // TODO
}
#[derive(Debug)]
pub struct BSPositionData {
    // TODO
}
#[derive(Debug)]
pub struct BSProceduralLightningController {
    // TODO
}


#[derive(Debug)]
pub struct BSSkyShaderProperty {
    // TODO
}

#[derive(Debug)]
pub struct BSTreeNode {
    // TODO
}

#[derive(Debug, NomLE)]
pub struct BSValueNode {
    pub node: NiNode,
    pub value: u32,
    pub value_node_flags: u8,
}
#[derive(Debug)]
pub struct BSWaterShaderProperty {
    // TODO
}
#[derive(Debug)]
pub struct BSWindModifier {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct BSXFlags {
    pub ni_extra_data: u32,
    pub integer_data: u32
}

#[derive(Debug, NomLE)]
pub struct NiBillboardNode {
    pub node: NiNode,
    pub billboard_mode: u16,
}
#[derive(Debug, NomLE)]
pub struct NiBinaryExtraData {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub data: Vec<u8>,
}
#[derive(Debug)]
pub struct NiBlendBoolInterpolator {
    // TODO
}

#[derive(Debug)]
pub struct NiBlendPoint3Interpolator {
    // TODO
}
#[derive(Debug)]
pub struct NiBoolData {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct NiBoolInterpolator {
    pub value: u8,
    pub data: u32,
}
#[derive(Debug, NomLE)]
pub struct NiBoolTimelineInterpolator {
    pub value: u8,
    pub data: u32,
}
#[derive(Debug)]
pub struct NiCamera {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct NiControllerManager {
    pub parent: NiTimeController,
    pub cumulative: Bool,
    #[nom(LengthCount = "le_u32")]
    pub controller_sequences: Vec<u32>,
    pub object_palette: u32
}

#[derive(Debug, NomLE)]
pub struct NiTimeController {
    pub next_controller: u32,
    pub flags: u16,
    pub frequency: f32,
    pub phase: f32,
    pub start_time: f32,
    pub stop_time: f32,
    pub target: u32,
    //pub unknown_integer: u32
}

#[derive(Debug, NomLE)]
pub struct NiControllerSequence {
    pub parent: NiSequence,
    pub weight: f32,
    pub text_keys: u32,
    pub cycle_type: CycleType,
    pub frequency: f32,
    pub start_time: f32,
    pub stop_time: f32,
    pub manager: u32,
    pub accum_root_name: u32,
    #[nom(LengthCount = "le_u16")]
    pub anim_note_arrays: Vec<u32>
}

#[derive(Debug, NomLE)]
pub struct NiSequence {
    pub name: u32,
    pub num_controlled_blocks: u32,
    pub array_grow_by: u32,
    #[nom(Count = "num_controlled_blocks")]
    pub controlled_blocks: Vec<ControlledBlock>
}

#[derive(Debug, NomLE)]
pub struct ControlledBlock {
    pub interpolator: u32,
    pub controller: u32,
    pub priority: u8,
    pub node_name: u32,
    pub property_type: u32,
    pub controller_type: u32,
    pub controller_id: u32,
    pub interpolator_id: u32,
}


#[derive(Debug, NomLE)]
pub struct NiFloatData {
    pub data: KeyGroup
}

#[derive(Debug)]
pub struct KeyGroup {
    pub num_keys: u32,
    pub key_type: KeyType,
    pub keys: Vec<Key>
}

impl Parse<&[u8]> for KeyGroup {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, num_keys) = le_u32(i)?;

        // The key type is only stored if there are keys
        if num_keys == 0 {
            return Ok((i, KeyGroup { num_keys, key_type: KeyType::LinearKey, keys: Vec::new() }));
        }

        let (i, key_type) = KeyType::parse(i)?;
        
        let mut data = i;
        let mut keys = Vec::new();

        for _index in 0..num_keys {
            let (i, key) = Key::parse(data, &key_type)?;
            data = i;
            keys.push(key);
        }
        Ok((data, KeyGroup { num_keys, key_type, keys }))
    
    }
}

#[derive(Debug)]
pub struct Key {
    pub time: f32,
    pub value: f32,
    pub forward: Option<f32>,
    pub backward: Option<f32>,
    pub tbc: Option<BSVec3>
}

impl<'a> Key {
    pub fn parse(i: &'a [u8], key_type: &KeyType) -> IResult<&'a [u8], Self> {
        match key_type {
            KeyType::LinearKey | KeyType::ConstKey | KeyType::XyzRotationKey => {
                let (i, time) = le_f32(i)?;
                let (i, value) = le_f32(i)?;
                Ok((i, Key { time, value, forward: None, backward: None, tbc: None }))
            }
            KeyType::QuadraticKey => {
                let (i, time) = le_f32(i)?;
                let (i, value) = le_f32(i)?;
                let (i, forward) = le_f32(i)?;
                let (i, backward) = le_f32(i)?;
                Ok((i, Key { time, value, forward: Some(forward), backward: Some(backward), tbc: None }))
            }
            KeyType::TbcKey => {
                let (i, time) = le_f32(i)?;
                let (i, value) = le_f32(i)?;
                let (i, tbc) = BSVec3::parse(i)?;
                Ok((i, Key { time, value, forward: None, backward: None, tbc: Some(tbc) }))
            }

        }
    }
}


#[derive(Debug, NomLE)]
pub struct NiFloatInterpolator {
    pub value: f32,
    pub data: u32
}
#[derive(Debug)]
pub struct NiLightColorController {
    // TODO
}
#[derive(Debug)]
pub struct NiLightDimmerController {
    // TODO
}
#[derive(Debug)]
pub struct NiLightRadiusController {
    // TODO
}

#[derive(Debug, NomLE)]
pub struct NiMultiTargetTransformController {
    pub parent: NiTimeController,
    #[nom(LengthCount = "le_u16")]
    pub extra_targets: Vec<u32>
}

#[derive(Debug)]
pub struct NiPSysAgeDeathModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysBombModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysBoundUpdateModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysBoxEmitter {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysColliderManager {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysCylinderEmitter {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysData {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysDragModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterDeclinationCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterDeclinationVarCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterInitialRadiusCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterLifeSpanCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterPlanarAngleCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysEmitterSpeedCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysGravityModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysGravityStrengthCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysInitialRotSpeedCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysInitialRotSpeedVarCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysMeshEmitter {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysModifierActiveCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysPlanarCollider {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysPositionModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysRotationModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysSpawnModifier {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysSphereEmitter {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysSphericalCollider {
    // TODO
}
#[derive(Debug)]
pub struct NiPSysUpdateCtlr {
    // TODO
}
#[derive(Debug)]
pub struct NiParticleSystem {
    // TODO
}
#[derive(Debug)]
pub struct NiPathInterpolator {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct NiPoint3Interpolator {
    pub value: BSVec3,
    pub data: u32,
}
#[derive(Debug)]
pub struct NiPointLight {
    // TODO
}
#[derive(Debug)]
pub struct NiPosData {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct NiStringExtraData {
    pub name: u32,
    pub value: u32,
}
#[derive(Debug, NomLE)]
pub struct NiStringsExtraData {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub values: Vec<SizedString32>,
}
#[derive(Debug, NomLE)]
pub struct NiSwitchNode {
    pub node: NiNode,
    pub switch_node_flags: u16,
    pub index: u32,
}
#[derive(Debug, NomLE)]
pub struct NiTransformController {
    pub parent: NiSingleInterpController,
}
#[derive(Debug)]
pub struct NiTransformData {
    // TODO
}
#[derive(Debug, NomLE)]
pub struct NiTransformInterpolator {
    pub translation: BSVec3,
    /// Stored in w, x, y, z order
    pub rotation: [f32; 4],
    pub scale: f32,
    pub data: u32,
}
#[derive(Debug, NomLE)]
pub struct NiVisController {
    pub parent: NiSingleInterpController,
}
#[derive(Debug, NomLE)]
pub struct BHKNPCollisionObject {
    pub target: u32,
    pub flags: u16,
    pub data: u32,
    pub body_id: u32,
}
#[derive(Debug, NomLE)]
pub struct BHKPhysicsSystem {
    #[nom(LengthCount = "le_u32")]
    pub data: Vec<u8>,
}
#[derive(Debug, NomLE)]
pub struct BHKRagdollSystem {
    #[nom(LengthCount = "le_u32")]
    pub data: Vec<u8>,
}


#[derive(Debug, NomLE)]
pub struct NiFloatInterpController {
    pub parent: NiSingleInterpController
}

#[derive(Debug, NomLE)]
pub struct NiSingleInterpController {
    pub parent: NiInterpController,
    pub interpolator: u32
}

#[derive(Debug, NomLE)]
pub struct NiInterpController {
    pub parent: NiTimeController
}

#[derive(Debug, NomLE)]
pub struct BSEffectShaderPropertyFloatController {
    pub parent: NiFloatInterpController,
    pub controlled_variable: EffectShaderControlledVariable
}

#[derive(Debug, NomLE)]
pub struct NiBlendFloatInterpolator {
    pub parent: NiBlendInterpolator,
    pub value: f32
}

#[derive(Debug, NomLE)]
pub struct NiBlendInterpolator {
    pub flags: u8,
    pub array_size: u8,
    pub weight_threshold: f32,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub interp_count: Option<u8>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub single_index: Option<u8>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub high_priority: Option<i8>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub next_high_priority: Option<i8>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub single_time: Option<f32>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub high_weights_sum: Option<f32>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub next_high_weights_sum: Option<f32>,
    #[nom(Cond = "!((flags & 1) != 0)")]
    pub high_ease_spinner: Option<f32>,
    #[nom(Cond = "!((flags & 1) != 0)", Count = "array_size")]
    pub interp_array_items: Option<Vec<InterpBlendItem>>
}


#[derive(Debug, NomLE)]
pub struct InterpBlendItem {
    pub interpolator: u32,
    pub weight: f32,
    pub normalized_weight: f32,
    pub priority: u8,
    pub ease_spinner: f32
}

/// A named moment in an animation
#[derive(Debug, NomLE)]
pub struct TextKey {
    pub time: f32,
    /// Index into the strings of the header
    pub value: u32
}

#[derive(Debug, NomLE)]
pub struct NiTextKeyExtraData {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub text_keys: Vec<TextKey>
}

#[derive(Debug, NomLE)]
pub struct ConnectPoint {
    pub parent: SizedString32,
    pub name: SizedString32,
    /// Stored in w, x, y, z order
    pub rotation: [f32; 4],
    pub translation: BSVec3,
    pub scale: f32
}

#[derive(Debug, NomLE)]
pub struct NiExtraData {
    pub string: u32
}

#[derive(Debug, NomLE)]
pub struct NiProperty {
    pub parent: NiObjectNET
}


#[derive(Debug, NomLE)]
pub struct BSSkinBoneData {
    #[nom(LengthCount = "le_u32")]
    pub bone_list: Vec<BSSkinBoneTrans>
}

#[derive(Debug, NomLE)]
pub struct BSSkinBoneTrans {
    pub bounding_sphere: Bounds,
    pub rotation: BSMatrix3,
    pub translation: BSVec3,
    pub scale: f32
}

impl BSSkinBoneTrans {
    pub fn into_matrix4(&self) -> BSMatrix4 {
        // let matrix = BSMatrix4(Mat4 {
        //     self.rotation.0[0], self.rotation.0[1], self.rotation.0[2], 0.0,
        //     self.rotation.0[3], self.rotation.0[4], self.rotation.0[5], 0.0,
        //     self.rotation.0[6], self.rotation.0[7], self.rotation.0[8], 0.0,
        //     self.translation.x, self.translation.y, self.translation.z, 1.0
        // });


        let mut m4 = glam::Mat4::from_mat3(self.rotation.0);
        m4.w_axis = glam::Vec4::new(self.translation.0.x, self.translation.0.y, self.translation.0.z, 1.0);
        BSMatrix4(m4)
    }
}

#[derive(Debug, NomLE, Clone)]
pub struct BSSkinInstance {
    /// Reference to [NiAVObject] (usually NiNode)
    pub skeleton_root: u32,

    /// Reference to [`BSSkinBoneData`]
    /// Also known as Inverse Bind Matrices
    pub data: u32,

    /// References to `NiNode`
    #[nom(LengthCount = "le_u32")]
    pub bones: Vec<u32>,
    
    #[nom(LengthCount = "le_u32")]
    pub scales: Vec<BSVec3>
}

#[derive(Debug, NomLE)]
pub struct NiAlphaProperty {
    pub parent: NiProperty,
    pub flags: AlphaFlags,
    pub threshold: u8
}

#[derive(Debug, NomLE, Clone)]
pub struct NiNode {
    pub av: NiAVObject,
    #[nom(LengthCount = "le_u32")]
    pub children: Vec<u32>,
}

impl NiNode {
    pub fn set_translation(&mut self, translation: NifTranslation) {
        self.av.translation = translation;
    }

    pub fn set_rotation(&mut self, rotation: NifRotation) {
        self.av.rotation = rotation;
    }

    pub fn set_scale(&mut self, scale: NifScale) {
        self.av.scale = scale;
    }

    pub fn set_collision_object(&mut self, collision_object: MaxRef) {
        self.av.collision_object = collision_object;
    }

    pub fn set_flags(&mut self, flags: NiAVObjectFlags) {
        self.av.flags = flags;
    }

    pub fn set_children(&mut self, children: Vec<u32>) {
        self.children = children;
    }
}

impl NiAVObjectTraits for NiNode {
    fn flags(&self) -> &NiAVObjectFlags {
        &self.av.flags
    }

    fn translation(&self) -> &NifTranslation {
        &self.av.translation
    }

    fn rotation(&self) -> &NifRotation {
        &self.av.rotation
    }

    fn scale(&self) -> &NifScale {
        &self.av.scale
    }

    fn collision_object(&self) -> &MaxRef {
        &self.av.collision_object
    }
}

impl NiObjectNETTraits for NiNode {
    fn name(&self) -> u32 {
        self.av.object.name
    }
}

#[derive(Debug, NomLE, Clone)]
pub struct NiObjectNET {
    pub name: u32,
    #[nom(LengthCount = "le_u32")]
    pub extra_data_list: Vec<u32>,
    pub controller: MaxRef,
}

pub trait NiObjectNETTraits {
    fn name(&self) -> u32;
}

#[derive(Debug, NomLE)]
pub struct NiDefaultAVObjectPalette {
    pub scene: u32,
    #[nom(LengthCount = "le_u32")]
    pub objs: Vec<NameIndex>,
}

#[derive(Debug, NomLE)]
pub struct NameIndex {
    pub name: SizedString32,
    pub index: u32,
}

#[derive(Debug, NomLE, Clone)]
pub struct NiAVObject {
    pub object: NiObjectNET,
    pub flags: NiAVObjectFlags,
    pub translation: NifTranslation,
    pub rotation: NifRotation,
    pub scale: NifScale,
    pub collision_object: MaxRef,
}

pub trait NiAVObjectTraits {
    fn flags(&self) -> &NiAVObjectFlags;
    fn translation(&self) -> &NifTranslation;
    fn rotation(&self) -> &NifRotation;
    fn scale(&self) -> &NifScale;
    fn collision_object(&self) -> &MaxRef;
}

impl NiObjectNETTraits for NiAVObject {
    fn name(&self) -> u32 {
        self.object.name
    }
}

#[derive(Debug, Clone)]
pub struct NiAVObjectFlags(u32);

impl NiAVObjectFlags {
    pub fn hidden(&self) -> bool {
        self.0 & 0x0001 != 0
    }

    pub fn mesh_collision(&self) -> bool {
        self.0 & 0x0002 != 0
    }

    pub fn box_collision(&self) -> bool {
        self.0 & 0x0004 != 0
    }

    pub fn has_collision(&self) -> bool {
        self.0 & 0x0020 != 0
    }
}

impl Parse<&[u8]> for NiAVObjectFlags {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (i, raw) = le_u32(i)?;

        Ok((i, NiAVObjectFlags(raw)))
    }
}
