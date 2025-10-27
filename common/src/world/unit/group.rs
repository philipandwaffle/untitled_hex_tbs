use std::ops::{Index, IndexMut};

use bevy::{ecs::resource::Resource, math::IVec3};
use serde::{Deserialize, Serialize};

use crate::world::unit::unit::Unit;

#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
pub struct Groups<T> {
    pub inner: Vec<Vec<T>>,
}
impl Groups<Unit> {
    pub fn find_unit_id(&self, hex: IVec3) -> Option<[usize; 2]> {
        let mut res = None;
        for team_i in 0..self.inner.len() {
            for unit_i in 0..self.inner[team_i].len() {
                if self.inner[team_i][unit_i].pos == hex {
                    res = Some([team_i, unit_i]);
                    break;
                }
            }
        }
        return res;
    }
    pub fn find_unit_i(&self, hex: IVec3) -> Option<usize> {
        if let Some(unit_id) = self.find_unit_id(hex) {
            return Some(unit_id[1]);
        } else {
            return None;
        }
    }

    pub fn apply_effects(&mut self) -> Vec<[usize; 2]> {
        let mut dead_units = vec![];
        for team_i in 0..self.inner.len() {
            for unit_i in 0..self.inner[team_i].len() {
                let unit = &mut self.inner[team_i][unit_i];
                unit.apply_effects();
                if unit.is_dead() {
                    dead_units.push([team_i, unit_i]);
                }
            }
        }
        return dead_units;
    }
}

impl<T> Default for Groups<T> {
    fn default() -> Self {
        Self { inner: vec![] }
    }
}
impl<T> Groups<T> {
    pub fn new(groups: Vec<Vec<T>>) -> Self {
        return Self { inner: groups };
    }

    pub fn get_unit(&self, id: &[usize; 2]) -> &T {
        return &self.inner[id[0]][id[1]];
    }
    pub fn get_unit_mut(&mut self, id: &[usize; 2]) -> &mut T {
        return &mut self.inner[id[0]][id[1]];
    }
}
impl<T> Index<[usize; 2]> for Groups<T> {
    type Output = T;

    fn index(&self, index: [usize; 2]) -> &Self::Output {
        return &self.inner[index[0]][index[1]];
    }
}
impl<T> IndexMut<[usize; 2]> for Groups<T> {
    fn index_mut(&mut self, index: [usize; 2]) -> &mut Self::Output {
        return &mut self.inner[index[0]][index[1]];
    }
}
