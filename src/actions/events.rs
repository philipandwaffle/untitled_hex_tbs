use bevy::{ecs::event::Event, math::IVec3};

use crate::{
    actions::queued_actions::{QueuedAttack, QueuedMovement},
    world::attack::attacks::Attack,
};

#[derive(Event, Debug)]
pub struct QueueMovementEv {
    pub unit_id: [usize; 2],
    pub queued_move: QueuedMovement,
}
impl QueueMovementEv {
    pub fn new(unit_id: [usize; 2], source: IVec3, dest: IVec3) -> Self {
        return Self {
            unit_id,
            queued_move: QueuedMovement::new(source, dest),
        };
    }
}

#[derive(Event)]
pub struct DequeueMovementEv {
    pub unit_id: [usize; 2],
}
impl DequeueMovementEv {
    pub fn new(unit_id: [usize; 2]) -> Self {
        return Self { unit_id };
    }
}

#[derive(Event, Debug)]
pub struct QueueAttackEv {
    pub unit_id: [usize; 2],
    pub attack_i: usize,
    pub queued_attack: QueuedAttack,
}
impl QueueAttackEv {
    pub fn new(unit_id: [usize; 2], attack_i: usize, target: IVec3, attack: Attack) -> Self {
        return Self {
            unit_id,
            attack_i,
            queued_attack: QueuedAttack::new(target, attack),
        };
    }
}
