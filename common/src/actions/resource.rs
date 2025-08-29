use std::collections::HashMap;

use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

use crate::actions::queued_actions::{QueuedAttack, QueuedMovement};

#[derive(Debug, Resource, Default, Deserialize, Serialize, Clone)]
pub struct QueuedActions {
    pub movements: HashMap<[usize; 2], Vec<QueuedMovement>>,
    pub attacks: HashMap<[usize; 2], Vec<QueuedAttack>>,
}
