use std::collections::HashMap;

use bevy::ecs::{entity::Entity, resource::Resource};

#[derive(Resource, Default)]
pub struct UnitLines {
    pub roots: HashMap<[usize; 2], Entity>,
}
