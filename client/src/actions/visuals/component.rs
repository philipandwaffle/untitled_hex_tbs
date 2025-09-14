use bevy::{
    asset::uuid::Uuid,
    ecs::{component::Component, entity::Entity},
    platform::collections::HashMap,
};

#[derive(Component)]
pub struct LineRoot {
    pub(crate) movement_lines: Vec<Entity>,
    pub(crate) attack_lines: HashMap<Uuid, Entity>,
}
impl LineRoot {
    pub fn new() -> Self {
        return Self {
            movement_lines: vec![],
            attack_lines: HashMap::default(),
        };
    }
}

#[derive(Component)]
pub struct Line;
