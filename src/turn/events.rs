use bevy::{ecs::event::Event, math::IVec3};

use crate::{
    turn::turn::{QueuedAttack, QueuedMove},
    world::attack::Attack,
};

#[derive(Event, Debug)]
pub struct QueueMovementEv {
    pub unit_i: usize,
    pub queued_move: QueuedMove,
}
impl QueueMovementEv {
    pub fn new(unit_i: usize, source: IVec3, dest: IVec3) -> Self {
        return Self {
            unit_i,
            queued_move: QueuedMove::new(source, dest),
        };
    }
}

#[derive(Event)]
pub struct DequeueMovementEv {
    unit_i: usize,
}
impl DequeueMovementEv {
    pub fn new(unit_i: usize) -> Self {
        return Self { unit_i };
    }
}

#[derive(Event, Debug)]
pub struct QueueAttackEv {
    pub unit_i: usize,
    pub queued_attack: QueuedAttack,
}
impl QueueAttackEv {
    pub fn new(unit_i: usize, source: IVec3, attack: Box<dyn Attack + Send + Sync>) -> Self {
        return Self {
            unit_i,
            queued_attack: QueuedAttack::new(source, attack),
        };
    }
}
