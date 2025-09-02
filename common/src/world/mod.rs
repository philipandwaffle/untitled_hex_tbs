use std::collections::{HashMap, VecDeque};

use crate::{
    actions::queued_actions::{QueuedAttack, QueuedMovement},
    consts::{BLOCKING_ENV_TYPES, BLOCKING_PROP_TYPES},
    world::{
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

pub mod attack;
pub mod effect;
pub mod hex_map;
pub mod unit;

impl Apply for (&mut HexSpace, &mut Groups<Unit>) {
    fn apply_movement_step(
        &mut self,
        movements: &mut HashMap<[usize; 2], VecDeque<QueuedMovement>>,
    ) {
        let (hex_space, units) = self;

        for unit_id in (movements.clone()).keys() {
            let u = units.get_unit_mut(unit_id);

            if let Some(unit_movements) = movements.get_mut(unit_id) {
                if let Some(m) = unit_movements.pop_front() {
                    u.pos += m.to;
                    if let Some(h) = hex_space.map.get_hex(&u.pos) {
                        if h.matches_filter(
                            &BLOCKING_ENV_TYPES.to_vec(),
                            &BLOCKING_PROP_TYPES.to_vec(),
                        ) {
                            //Validation?
                        }

                        // Collect effects
                        u.effects.extend_from_slice(&h.effects);
                    }
                }
            }
        }
    }
    fn apply_attacks(&mut self, attacks: HashMap<[usize; 2], Vec<QueuedAttack>>) {
        let (hex_space, _) = self;

        hex_space.apply_attacks(
            attacks
                .iter()
                .flat_map(|(_, attacks)| attacks.clone())
                .collect(),
        );
    }

    fn apply_hex_effects(&mut self) {
        let (hex_space, units) = self;

        for group_id in 0..units.inner.len() {
            for unit_i in 0..units.inner[group_id].len() {
                let u = units.get_unit_mut(&[group_id, unit_i]);

                if let Some(h) = hex_space.map.get_hex(&u.pos) {
                    u.effects.extend_from_slice(&h.effects);
                }
            }
        }
    }
}

pub trait Apply {
    fn validate() {
        todo!();
    }
    fn apply_movement_step(
        &mut self,
        movements: &mut HashMap<[usize; 2], VecDeque<QueuedMovement>>,
    );
    fn apply_attacks(&mut self, attacks: HashMap<[usize; 2], Vec<QueuedAttack>>);
    fn apply_hex_effects(&mut self);
}
