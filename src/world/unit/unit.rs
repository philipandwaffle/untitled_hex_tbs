use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

use bevy::{ecs::resource::Resource, math::IVec3};

#[derive(Debug)]
pub struct Unit {
    pub pos_hex: IVec3,
    pub cur_health: u32,
    pub max_health: u32,
    pub cur_ap: u32,
    pub max_ap: u32,
}
impl Unit {
    pub fn new(pos: IVec3, max_health: u32, max_ap: u32) -> Self {
        return Self {
            pos_hex: pos,
            cur_health: max_health,
            max_health,
            cur_ap: max_ap,
            max_ap,
        };
    }

    pub fn r#move(&mut self, target_hex: IVec3) {
        self.pos_hex = target_hex;
    }
}
impl Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hex_pos: {} ", self.pos_hex)?;
        write!(f, "cur_health: {} ", self.cur_health)?;
        write!(f, "max_health: {} ", self.max_health)?;
        write!(f, "cur_ap: {} ", self.cur_ap)?;
        write!(f, "max_ap: {} ", self.max_ap)?;
        Ok(())
    }
}
