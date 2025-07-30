use bevy::{
    app::Plugin,
    ecs::{
        event::{Event, EventReader},
        resource::Resource,
        system::{Res, ResMut},
    },
    math::IVec3,
    platform::collections::HashMap,
};

use crate::{state_machine::turn_sm::TurnData, world::attack::Attack};

#[derive(Event)]
struct QueueMovementEv {
    unit_i: usize,
    queued_move: QueuedMove,
}

#[derive(Event)]
struct QueueAttackEv {
    unit_i: usize,
    queued_attack: QueuedAttack,
}

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<QueueMovementEv>()
            .add_event::<QueueAttackEv>()
            .insert_resource(Turns::new(1));
    }
}

fn queue_movement(
    mut movement_events: EventReader<QueueMovementEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<Turns>,
) {
    for m in movement_events.read() {
        turns.inner[turn_data.group_id].push_movement(&m.unit_i, m.queued_move.clone());
    }
}
fn queue_attacks(
    mut attack_events: EventReader<QueueAttackEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<Turns>,
) {
    for a in attack_events.read() {
        turns.inner[turn_data.group_id].push_attack(&a.unit_i, a.queued_attack.clone());
    }
}

#[derive(Resource)]
pub struct Turns {
    inner: Vec<Turn>,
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
struct QueuedMove {
    source: IVec3,
    dest: IVec3,
}
impl QueuedMove {
    pub fn new(source: IVec3, dest: IVec3) -> Self {
        return Self { source, dest };
    }
}

struct QueuedAttack {
    target: IVec3,
    attack: Box<dyn Attack + Send + Sync>,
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
