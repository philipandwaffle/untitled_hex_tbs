use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

use bevy::{ecs::resource::Resource, math::IVec3};

use crate::world::{attack::Attack, hex_map::hex::ICubeHex};

// #[derive(Debug)]
pub struct Unit {
    pub pos_hex: IVec3,
    pub cur_hp: u32,
    pub max_hp: u32,
    pub cur_ap: u32,
    pub max_ap: u32,
    pub attacks: [Box<dyn Attack + Send + Sync>; 3],
    pub speed: f32,
}
impl Unit {
    pub fn new(
        pos: IVec3,
        max_hp: u32,
        max_ap: u32,
        attacks: [Box<dyn Attack + Send + Sync>; 3],
        speed: f32,
    ) -> Self {
        return Self {
            pos_hex: pos,
            cur_hp: max_hp,
            max_hp,
            cur_ap: max_ap,
            max_ap,
            attacks,
            speed,
        };
    }

    pub fn get_move_range(&self) -> u32 {
        return (self.cur_ap as f32 * self.speed) as u32;
    }
    pub fn can_move(&self, target_hex: IVec3) -> bool {
        return target_hex.hex_distance(self.pos_hex) <= self.get_move_range();
    }

    pub fn perform_move(&mut self, target_hex: IVec3) {
        self.pos_hex = target_hex;
        self.cur_ap -= (target_hex.hex_distance(self.pos_hex) as f32 / self.speed) as u32;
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
}
impl Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hex_pos: {} ", self.pos_hex)?;
        write!(f, "cur_health: {} ", self.cur_hp)?;
        write!(f, "max_health: {} ", self.max_hp)?;
        write!(f, "cur_ap: {} ", self.cur_ap)?;
        write!(f, "max_ap: {} ", self.max_ap)?;
        Ok(())
    }
}
