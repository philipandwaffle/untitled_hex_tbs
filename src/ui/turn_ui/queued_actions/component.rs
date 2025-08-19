use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component)]
pub struct QueuedActionsRoot;

#[derive(Component, Default)]
pub struct QueuedMovementsRoot {
    pub inner: Vec<Entity>,
}

#[derive(Component)]
pub struct DequeueMovementButton;

#[derive(Component)]
pub struct DequeueAttackButton {
    pub index: usize,
}
impl DequeueAttackButton {
    pub fn new(index: usize) -> Self {
        return Self { index };
    }
}

#[derive(Component, Default)]
pub struct QueuedAttacksRoot {
    pub inner: Vec<Entity>,
}
