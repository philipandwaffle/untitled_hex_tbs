use std::fmt::Display;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::attacks::attack::Attack,
    effect::{Effect, EffectType},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unit {
    pub pos: IVec3,
    pub cur_hp: u32,
    pub max_hp: u32,
    pub cur_ap: u32,
    pub max_ap: u32,
    pub cur_mp: u32,
    pub max_mp: u32,
    pub attacks: [Attack; 3],
    pub effects: Vec<EffectType>,
}
impl Unit {
    pub fn new(max_hp: u32, max_ap: u32, max_mp: u32, attacks: [Attack; 3]) -> Self {
        return Self {
            pos: IVec3::ZERO,
            cur_hp: max_hp,
            max_hp,
            cur_ap: max_ap,
            max_ap,
            cur_mp: max_mp,
            max_mp,
            attacks,
            effects: vec![],
        };
    }

    pub fn with_pos(mut self, pos: IVec3) -> Self {
        self.pos = pos;
        return self;
    }

    pub fn get_move_range(&self) -> u32 {
        return self.cur_mp;
    }

    pub fn can_move(&self, distance: usize) -> bool {
        return distance as u32 <= self.get_move_range();
    }

    pub fn can_attack(&self, attack_index: usize) -> bool {
        return self.attacks[attack_index].get_ap_cost() <= self.cur_ap;
    }

    pub fn apply_attack_cost(&mut self, add: bool, cost: u32) {
        if add {
            self.cur_ap += cost;
        } else {
            self.cur_ap -= cost;
        }
    }

    pub fn apply_move_cost(&mut self, add: bool, distance: usize) {
        if add {
            self.cur_mp += distance as u32;
        } else {
            self.cur_mp -= distance as u32;
        }
    }

    pub fn get_attack_text(&self) -> [String; 3] {
        return self
            .attacks
            .iter()
            .map(|a| format!("{}\n{}", a.get_name(), a.get_description()))
            .collect::<Vec<String>>()
            .try_into()
            .unwrap();
    }

    // eliminate and merge effects of similar types
    pub fn squash_effects(&mut self) {
        self.effects.sort();
    }

    pub fn apply_effects(&mut self) {
        for i in 0..self.effects.len() {
            let e = self.effects[i];
            e.apply(self);
        }
    }

    pub fn is_dead(&self) -> bool {
        return self.cur_hp == 0;
    }

    pub fn reset(&mut self) {
        self.cur_ap = self.max_ap;
        self.cur_mp = self.max_mp
    }
}
impl Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hex_pos: {} ", self.pos)?;
        write!(f, "cur_health: {} ", self.cur_hp)?;
        write!(f, "max_health: {} ", self.max_hp)?;
        write!(f, "cur_ap: {} ", self.cur_ap)?;
        write!(f, "max_ap: {} ", self.max_ap)?;
        Ok(())
    }
}
