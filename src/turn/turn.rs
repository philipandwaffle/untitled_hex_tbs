use bevy::{ecs::resource::Resource, math::IVec3, platform::collections::HashMap};

use crate::world::attack::Attack;

#[derive(Resource)]
pub struct Turn {
    movements: HashMap<usize, Vec<Movement>>,
    assaults: HashMap<usize, Vec<Assault>>,
}
impl Turn {
    pub fn new() -> Self {
        return Self {
            movements: HashMap::new(),
            assaults: HashMap::new(),
        };
    }

    pub fn push_movement(&mut self, unit_index: &usize, movement: Movement) -> Result<(), ()> {
        if let Some(unit_movements) = self.movements.get_mut(unit_index) {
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
    pub fn pop_movement(&mut self, unit_index: &usize) -> Option<Movement> {
        if let Some(unit_movements) = self.movements.get_mut(unit_index) {
            return unit_movements.pop();
        }
        return None;
    }
    pub fn clear_movement(&mut self, unit_index: &usize) {
        if let Some(unit_movements) = self.movements.get_mut(unit_index) {
            unit_movements.clear();
        }
    }

    pub fn push_assault(&mut self, unit_index: &usize, assault: Assault) -> Result<(), ()> {
        if let Some(unit_assault) = self.assaults.get_mut(unit_index) {
            unit_assault.push(assault);
            return Ok(());
        }
        return Err(());
    }
    pub fn pop_assault_at(&mut self, unit_index: &usize, assault_index: usize) -> Option<Assault> {
        if let Some(unit_assaults) = self.assaults.get_mut(unit_index) {
            if unit_assaults.len() >= assault_index {
                return None;
            }
            return Some(unit_assaults.remove(assault_index));
        }
        return None;
    }
}

struct Movement {
    source: IVec3,
    dest: IVec3,
}
impl Movement {
    pub fn new(source: IVec3, dest: IVec3) -> Self {
        return Self { source, dest };
    }
}

struct Assault {
    target: IVec3,
    attack: Box<dyn Attack + Send + Sync>,
}
impl Assault {
    pub fn new(target: IVec3, attack: Box<dyn Attack + Send + Sync>) -> Self {
        return Self { target, attack };
    }
}
