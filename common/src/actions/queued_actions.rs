use std::fmt::Debug;

use bevy::math::IVec3;

use crate::world::attack::attacks::attack::Attack;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct QueuedMovement {
    pub from: IVec3,
    pub to: IVec3,
}
impl QueuedMovement {
    pub fn new(source: IVec3, dest: IVec3) -> Self {
        return Self {
            from: source,
            to: dest,
        };
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct QueuedAttack {
    pub source: IVec3,
    pub target: IVec3,
    pub attack: Attack,
}
impl QueuedAttack {
    pub fn new(source: IVec3, target: IVec3, attack: Attack) -> Self {
        return Self {
            source,
            target,
            attack,
        };
    }
}
impl Debug for QueuedAttack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QueuedAttack")
            .field("target", &self.target)
            .field("attack", &self.attack.get_name())
            .finish()
    }
}
