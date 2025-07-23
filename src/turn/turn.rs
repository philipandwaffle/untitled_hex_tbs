use bevy::{ecs::resource::Resource, math::IVec3, platform::collections::HashMap};

use crate::world::attack::Attack;

#[derive(Resource)]
pub struct Turn {
    movements: HashMap<usize, Vec<Movement>>,
    assaults: HashMap<usize, Vec<Assault>>,
}

struct Movement {
    source: IVec3,
    dest: IVec3,
}

struct Assault {
    target: IVec3,
    attack: Box<dyn Attack + Send + Sync>,
}
