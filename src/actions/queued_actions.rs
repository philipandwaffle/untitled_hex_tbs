use std::fmt::Debug;

use bevy::math::IVec3;

use crate::world::attack::attacks::Attack;

#[derive(Clone, Debug)]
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

#[derive(Clone)]
pub struct QueuedAttack {
    pub target: IVec3,
    pub attack: Attack,
}
impl QueuedAttack {
    pub fn new(target: IVec3, attack: Attack) -> Self {
        return Self { target, attack };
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
