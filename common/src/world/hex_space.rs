use bevy::{
    ecs::resource::Resource,
    math::{IVec3, Vec2, Vec3, vec2, vec3},
};
use serde::{Deserialize, Serialize};

use crate::{
    actions::{queued_actions::QueuedAttack, resource::PlayerActions},
    consts::{BLOCKING_ENV_TYPES, BLOCKING_PROP_TYPES},
    world::{
        attack::applicator::applicator_type::Applicator,
        hex::{hex::Hex, hex_extension::CubeHex},
        hex_map::HexMap,
        unit::{group::Groups, unit::Unit},
    },
};

pub const SQRT_3: f32 = 1.732050807568877293527446341505872367_f32;
const ORIENTATION: [f32; 9] = [
    3.0 * 0.5,
    0.0,
    SQRT_3 * 0.5,
    SQRT_3,
    2.0 / 3.0,
    0.0,
    -1.0 / 3.0,
    SQRT_3 / 3.0,
    0.0,
];

#[derive(Debug, Resource, Clone, Serialize, Deserialize)]
pub struct HexSpace {
    pub map: HexMap<Hex>,
    pub groups: Groups<Unit>,
    pub size: Vec2,
    origin: Vec2,
}
impl HexSpace {
    pub fn new(size: Vec2, origin: Vec2) -> Self {
        return Self {
            map: HexMap::new(),
            groups: Groups::default(),
            size,
            origin,
        };
    }

    pub fn ihex_to_pixel(&self, hex: IVec3) -> Vec2 {
        return self.hex_to_pixel(vec3(hex.x as f32, hex.y as f32, hex.z as f32));
    }
    pub fn hex_to_pixel(&self, hex: Vec3) -> Vec2 {
        let x = 1.5 * hex.x * self.size.x;
        let y = ((SQRT_3 / 2.0 * hex.x) + (SQRT_3 * hex.y)) * self.size.y;

        return self.origin + vec2(x, y);
    }
    pub fn pixel_to_ihex(&self, pos: Vec2) -> IVec3 {
        let pos = pos;
        let pt = vec2(
            (pos.x - self.origin.x) / self.size.x,
            (pos.y - self.origin.y) / self.size.y,
        );

        let q = 2.0 / 3.0 * pt.x;
        let r = (-1.0 / 3.0 * pt.x) + (SQRT_3 / 3.0 * pt.y);

        return vec3(q, r, -q - r).hex_round();
    }

    pub fn apply_actions(&mut self, mut players_actions: Vec<PlayerActions>) {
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
    pub fn apply_movement_step(
        &mut self,
        players_actions: &mut Vec<PlayerActions>,
        occupied: &mut Vec<IVec3>,
    ) {
        // let (hex_space, units) = self;

        for player_actions in players_actions.iter_mut() {
            let group_i = player_actions.group_id;

            for (unit_i, unit_actions) in player_actions.actions.iter_mut() {
                if let Some(movement) = unit_actions.movements.pop_front() {
                    let u = self.groups.get_unit_mut(&[group_i, *unit_i]);

                    if let Some(h) = self.map.get_hex(&u.pos) {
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
    pub fn apply_attacks(&mut self, players_actions: &mut Vec<PlayerActions>) {
        for a in players_actions.iter().flat_map(|player_actions| {
            player_actions.actions.iter().flat_map(|(_, unit_actions)| {
                unit_actions
                    .attacks
                    .values()
                    .into_iter()
                    .map(|a| a.clone())
                    .collect::<Vec<QueuedAttack>>()
            })
        }) {
            a.attack
                .applicator
                .apply_effects(a.attack.effects, a.source, a.target, self);
        }

        for player_actions in players_actions.iter_mut() {
            for (_, unit_actions) in player_actions.actions.iter_mut() {
                unit_actions.attacks.clear();
            }
        }
    }

    pub fn apply_hex_effects(&mut self) -> Vec<[usize; 2]> {
        let mut dead_units = vec![];
        for group_id in 0..self.groups.inner.len() {
            for unit_i in 0..self.groups.inner[group_id].len() {
                let unit_id = [group_id, unit_i];
                let u = self.groups.get_unit_mut(&unit_id);
                u.reset();

                if let Some(h) = self.map.get_hex(&u.pos) {
                    u.effects.extend_from_slice(&h.effects);
                    if u.is_dead() {
                        dead_units.push(unit_id);
                    }
                }
            }
        }
        return dead_units;
    }
}
