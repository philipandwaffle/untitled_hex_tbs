use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component)]
pub struct LineRoot {
    pub(crate) movement_lines: Vec<Entity>,
    pub(crate) attack_lines: Vec<Entity>,
}
impl LineRoot {
    pub fn new() -> Self {
        return Self {
            movement_lines: vec![],
            attack_lines: vec![],
        };
    }
}

#[derive(Component)]
pub struct Line;
