use bevy::{
    app::Plugin,
    ecs::{event::Event, resource::Resource},
    math::IVec3,
    platform::collections::HashMap,
};

use crate::world::attack::Attack;

struct QueueMovementEv {
    unit_id: [usize; 2],
    queued_move: QueuedMove,
}

struct QueueAttackEv {
    unit_id: [usize; 2],
    queued_attack: QueuedAttack,
}

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(Turn::default());
    }
}

#[derive(Resource, Default)]
pub struct Turn {
    moves: HashMap<usize, Vec<QueuedMove>>,
    attacks: HashMap<usize, Vec<QueuedAttack>>,
}
impl Turn {
    pub fn push_movement(&mut self, unit_id: &usize, movement: QueuedMove) -> Result<(), ()> {
        if let Some(unit_movements) = self.moves.get_mut(unit_id) {
            if let Some(last_movement) = unit_movements.last() {
                if last_movement.dest == movement.source {
                    unit_movements.push(movement);
                    return Ok(());
                }
            } else {
                unit_movements.push(movement);
                return Ok(());
            }
        }
        return Err(());
    }
    pub fn pop_movement(&mut self, unit_id: &usize) -> Option<QueuedMove> {
        if let Some(unit_movements) = self.moves.get_mut(unit_id) {
            return unit_movements.pop();
        }
        return None;
    }
    pub fn clear_movement(&mut self, unit_id: &usize) {
        if let Some(unit_movements) = self.moves.get_mut(unit_id) {
            unit_movements.clear();
        }
    }

    pub fn push_assault(&mut self, unit_id: &usize, assault: QueuedAttack) -> Result<(), ()> {
        if let Some(unit_assault) = self.attacks.get_mut(unit_id) {
            unit_assault.push(assault);
            return Ok(());
        }
        return Err(());
    }
    pub fn pop_assault_at(
        &mut self,
        unit_id: &usize,
        assault_index: usize,
    ) -> Option<QueuedAttack> {
        if let Some(unit_assaults) = self.attacks.get_mut(unit_id) {
            if unit_assaults.len() >= assault_index {
                return None;
            }
            return Some(unit_assaults.remove(assault_index));
        }
        return None;
    }
}

#[derive(Event)]
struct QueuedMove {
    source: IVec3,
    dest: IVec3,
}
impl QueuedMove {
    pub fn new(source: IVec3, dest: IVec3) -> Self {
        return Self { source, dest };
    }
}

#[derive(Event)]
struct QueuedAttack {
    target: IVec3,
    attack: Box<dyn Attack + Send + Sync>,
}
impl QueuedAttack {
    pub fn new(target: IVec3, attack: Box<dyn Attack + Send + Sync>) -> Self {
        return Self { target, attack };
    }
}
