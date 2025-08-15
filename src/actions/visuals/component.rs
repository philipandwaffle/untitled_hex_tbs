use bevy::{
    ecs::{component::Component, entity::Entity},
    render::view::Visibility,
    transform::components::Transform,
};

#[derive(Component)]
pub struct LineRoot {
    unit_id: [usize; 2],
    trans: Transform,
    vis: Visibility,
    pub(crate) movement_lines: Vec<Entity>,
    pub(crate) attack_lines: [Entity; 3],
}
impl LineRoot {
    pub fn new(unit_id: [usize; 2]) -> Self {
        return Self {
            unit_id: unit_id,
            trans: Transform::default(),
            vis: Visibility::Visible,
            movement_lines: vec![],
            attack_lines: [Entity::PLACEHOLDER; 3],
        };
    }
}

#[derive(Component)]
pub struct Line;
