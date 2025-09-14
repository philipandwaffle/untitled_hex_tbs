use bevy::{log::trace, math::IVec3};

use crate::{
    actions::{queued_actions::QueuedAttack, resource::PlayerActions},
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
    fn apply_actions(&mut self, mut players_actions: Vec<PlayerActions>) {
        let mut occupied = vec![];

        while !players_actions.iter().all(|player_actions| {
            player_actions
                .actions
                .iter()
                .all(|(_, unit_actions)| unit_actions.movements.is_empty())
        }) {
            self.apply_movement_step(&mut players_actions, &mut occupied);
        }

        self.apply_attacks(&mut players_actions);
        self.apply_hex_effects();
    }
    fn apply_movement_step(
        &mut self,
        players_actions: &mut Vec<PlayerActions>,
        occupied: &mut Vec<IVec3>,
    ) {
        println!("Applying movement step");
        let (hex_space, units) = self;

        for player_actions in players_actions.iter_mut() {
            let group_i = player_actions.group_id;
            println!("Applying movement for player {group_i}");
            for (unit_i, unit_actions) in player_actions.actions.iter_mut() {
                println!("Applying movement for unit {unit_i    }");
                if let Some(movement) = unit_actions.movements.pop_front() {
                    println!("{movement:?}");
                    let u = units.get_unit_mut(&[group_i, *unit_i]);

                    if let Some(h) = hex_space.map.get_hex(&u.pos) {
                        // If last movement check if space is occupied
                        let moves_left = unit_actions.movements.len();
                        if moves_left == 1 {
                            // can't move to occupied space so turn get's skipped
                            if occupied.contains(&movement.to) {
                                unit_actions.attacks.clear();
                                continue;
                            }
                        } else if moves_left == 0 {
                            occupied.push(movement.to);
                        }

                        // If hex is blocked cancel the rest of the action
                        if h.matches_filter(
                            &BLOCKING_ENV_TYPES.to_vec(),
                            &BLOCKING_PROP_TYPES.to_vec(),
                        ) {
                            unit_actions.attacks.clear();
                            unit_actions.movements.clear();
                            continue;
                        }

                        // move unit and collect effects
                        u.effects.extend_from_slice(&h.effects);
                        u.pos = movement.to;
                    }
                }
            }
        }
    }
    fn apply_attacks(&mut self, players_actions: &mut Vec<PlayerActions>) {
        let (hex_space, _) = self;

        hex_space.apply_attacks(
            players_actions
                .iter()
                .flat_map(|player_actions| {
                    player_actions.actions.iter().flat_map(|(_, unit_actions)| {
                        unit_actions
                            .attacks
                            .values()
                            .into_iter()
                            .map(|a| a.clone())
                            .collect::<Vec<QueuedAttack>>()
                    })
                })
                .collect(),
        );

        for player_actions in players_actions.iter_mut() {
            for (_, unit_actions) in player_actions.actions.iter_mut() {
                unit_actions.attacks.clear();
            }
        }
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
    fn apply_actions(&mut self, players_actions: Vec<PlayerActions>);
    fn validate() {
        todo!();
    }
    fn apply_movement_step(
        &mut self,
        players_actions: &mut Vec<PlayerActions>,
        occupied: &mut Vec<IVec3>,
    );
    fn apply_attacks(&mut self, players_actions: &mut Vec<PlayerActions>);
    fn apply_hex_effects(&mut self);
}
