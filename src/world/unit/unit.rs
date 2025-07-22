use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

use bevy::{
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{IVec3, Vec2, vec2, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, Material2d, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    spawnable::Spawnable,
    world::{
        consts::{UNIT_SCALE, UNIT_Z},
        hex_map::hex_space::HexSpace,
    },
};

#[derive(Default)]
pub struct UnitGroups {
    groups: Vec<Vec<Unit>>,
}
impl UnitGroups {
    pub fn new(groups: Vec<Vec<Unit>>) -> Self {
        return Self { groups };
    }
}
impl Index<[usize; 2]> for UnitGroups {
    type Output = Unit;

    fn index(&self, index: [usize; 2]) -> &Self::Output {
        return &self.groups[index[0]][index[1]];
    }
}
impl IndexMut<[usize; 2]> for UnitGroups {
    fn index_mut(&mut self, index: [usize; 2]) -> &mut Self::Output {
        return &mut self.groups[index[0]][index[1]];
    }
}

#[derive(Debug)]
pub struct Unit {
    pub pos_hex: IVec3,
    pub cur_health: usize,
    pub max_health: usize,
    pub cur_ap: usize,
    pub max_ap: usize,
}
impl Unit {
    pub fn new(pos: IVec3, max_health: usize, max_ap: usize) -> Self {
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
