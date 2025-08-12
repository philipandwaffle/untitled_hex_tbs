use bevy::{ecs::{component::Component, entity::Entity}, render::view::Visibility, transform::components::Transform};

#[derive(Component)]
pub struct LineRoot {
    unit_id: [usize; 2],
    trans: Transform,
    vis: Visibility,
    pub(crate) movement_lines: Vec<Entity>,
    attack_lines: Vec<Entity>,
}
impl LineRoot {
    pub fn new(unit_id: [usize; 2]) -> Self {
        return Self {
            unit_id: unit_id,
            trans: Transform::default(),
            vis: Visibility::Visible,
            movement_lines: vec![],
            attack_lines: vec![],
        };
    }
}

#[derive(Component)]
pub struct Line;