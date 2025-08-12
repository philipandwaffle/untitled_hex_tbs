use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component)]
pub struct QueuedActionsRoot;

#[derive(Component, Default)]
pub struct QueuedMovementsRoot {
    pub inner: Vec<Entity>,
}

#[derive(Component)]
pub struct DequeueMovementButton;

#[derive(Component, Default)]
pub struct QueuedAttacksRoot {
    attacks: Vec<Entity>,
}
