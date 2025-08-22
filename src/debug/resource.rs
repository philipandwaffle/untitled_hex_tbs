use bevy::ecs::resource::Resource;

#[derive(Resource)]
pub struct DebugSelectUnitEv;
#[derive(Resource)]
pub struct DebugSelectAttackEv;
#[derive(Resource)]
pub struct DebugClearLayerEv;
#[derive(Resource)]
pub struct DebugUpdateHoverEv;
#[derive(Resource)]
pub struct DebugUpdateTraversableEv;
#[derive(Resource)]
pub struct DebugUpdateAttackableEv;
#[derive(Resource)]
pub struct DebugUpdateAttackingEv;
#[derive(Resource)]
pub struct DebugQueueMovementEv;
#[derive(Resource)]
pub struct DebugQueueAttackEv;
