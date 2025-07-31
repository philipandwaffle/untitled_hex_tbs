use bevy::{ecs::resource::Resource, math::IVec3, platform::collections::HashMap};

use crate::world::attack::Attack;

#[derive(Resource)]
pub struct Turns {
    pub inner: Vec<Turn>,
}
impl Turns {
    pub fn new(num_groups: usize) -> Self {
        return Self {
            inner: vec![Turn::default(); num_groups],
        };
    }
}

#[derive(Resource, Default, Clone)]
pub struct Turn {
    pub moves: HashMap<usize, Vec<QueuedMove>>,
    pub attacks: HashMap<usize, Vec<QueuedAttack>>,
}
impl Turn {
    pub fn push_movement(&mut self, unit_id: &usize, movement: QueuedMove) -> Result<(), ()> {
        if let Some(unit_movements) = self.moves.get_mut(unit_id) {
            if let Some(last_movement) = unit_movements.last() {
                if last_movement.to == movement.from {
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

    pub fn push_attack(&mut self, unit_id: &usize, assault: QueuedAttack) -> Result<(), ()> {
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

#[derive(Clone)]
pub struct QueuedMove {
    pub from: IVec3,
    pub to: IVec3,
}
impl QueuedMove {
    pub fn new(source: IVec3, dest: IVec3) -> Self {
        return Self {
            from: source,
            to: dest,
        };
    }
}

pub struct QueuedAttack {
    pub target: IVec3,
    pub attack: Box<dyn Attack + Send + Sync>,
}
impl QueuedAttack {
    pub fn new(target: IVec3, attack: Box<dyn Attack + Send + Sync>) -> Self {
        return Self { target, attack };
    }
}
impl Clone for QueuedAttack {
    fn clone(&self) -> Self {
        return Self {
            target: self.target,
            attack: self.attack.clone_attack(),
        };
    }
}
