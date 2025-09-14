use bevy::{
    asset::uuid::{self, Uuid},
    ecs::component::Component,
};

#[derive(Component)]
pub struct QueuedActionsRoot;

#[derive(Component)]
pub struct QueuedMovementsListRoot;

#[derive(Component, Default)]
pub struct QueuedMovementsListMarker;

#[derive(Component)]
pub struct DequeueMovementButton;

#[derive(Component, Default)]
pub struct QueuedAttacksListRoot;
#[derive(Component, Default)]
pub struct QueuedAttacksListMarker;

#[derive(Component)]
pub struct DequeueAttackButton {
    pub id: Uuid,
}
impl DequeueAttackButton {
    pub fn new(id: Uuid) -> Self {
        return Self { id };
    }
}
