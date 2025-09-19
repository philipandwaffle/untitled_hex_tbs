use std::collections::HashMap;

use bevy::{
    asset::uuid::Uuid,
    ecs::{entity::Entity, resource::Resource},
};

#[derive(Resource, Default)]
pub struct UnitsLines {
    pub roots: HashMap<[usize; 2], UnitLines>,
}

pub struct UnitLines {
    pub(crate) movement_lines: Vec<Entity>,
    pub(crate) attack_lines: HashMap<Uuid, Entity>,
}
impl UnitLines {
    pub fn new() -> Self {
        return Self {
            movement_lines: vec![],
            attack_lines: HashMap::default(),
        };
    }
}
