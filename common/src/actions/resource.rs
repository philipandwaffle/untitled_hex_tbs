use std::collections::{HashMap, VecDeque};

use bevy::{asset::uuid::Uuid, ecs::resource::Resource, math::IVec3};
use serde::{Deserialize, Serialize};

use crate::actions::queued_actions::{QueuedAttack, QueuedMovement};

#[derive(Debug, Resource, Default, Deserialize, Serialize, Clone)]
pub struct PlayersActions(pub Vec<PlayerActions>);

#[derive(Debug, Resource, Default, Deserialize, Serialize, Clone)]
pub struct PlayerActions {
    pub group_id: usize,
    pub actions: HashMap<usize, UnitActions>,
}
impl PlayerActions {
    pub fn get_unit_id(&self, unit_i: usize) -> [usize; 2] {
        return [self.group_id, unit_i];
    }

    pub fn get_unit_actions_mut(&mut self, unit_i: usize) -> Option<&mut UnitActions> {
        return self.actions.get_mut(&unit_i);
    }

    pub fn get_unit_actions(&self, unit_i: usize) -> Option<&UnitActions> {
        return self.actions.get(&unit_i);
    }

    pub fn get_final_unit_pos(&self, unit_i: &usize) -> Option<IVec3> {
        if let Some(unit_actions) = self.actions.get(unit_i) {
            if let Some(last_move) = unit_actions.movements.iter().last() {
                return Some(last_move.to);
            }
        }
        return None;
    }

    pub fn clear_actions(mut self) -> Self {
        self.actions.clear();
        return self;
    }
}

#[derive(Debug, Default, Deserialize, Serialize, Clone)]
pub struct UnitActions {
    pub movements: VecDeque<QueuedMovement>,
    pub attacks: HashMap<Uuid, QueuedAttack>,
}
impl UnitActions {
    pub fn with_movement(mut self, movement: QueuedMovement) -> Self {
        self.movements.push_back(movement);
        return self;
    }

    pub fn with_attack(mut self, uuid: Uuid, attack: QueuedAttack) -> Self {
        self.attacks.insert(uuid, attack);
        return self;
    }
}
