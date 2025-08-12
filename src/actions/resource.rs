use std::collections::HashMap;

use bevy::ecs::resource::Resource;

use crate::actions::queued_actions::{QueuedAttack, QueuedMovement};

#[derive(Resource, Default, Clone)]
pub struct QueuedActions {
    pub movements: HashMap<[usize; 2], Vec<QueuedMovement>>,
    pub attacks: HashMap<[usize; 2], Vec<QueuedAttack>>,
}
