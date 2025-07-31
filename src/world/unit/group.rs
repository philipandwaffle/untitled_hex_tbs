use std::ops::{Index, IndexMut};

use bevy::{ecs::resource::Resource, math::IVec3};

use crate::world::unit::unit::Unit;

#[derive(Default, Resource)]
pub struct Groups {
    pub inner: Vec<Vec<Unit>>,
}
impl Groups {
    pub fn new(groups: Vec<Vec<Unit>>) -> Self {
        return Self { inner: groups };
    }

    pub fn find_unit(&self, hex: IVec3) -> Option<[usize; 2]> {
        let mut res = None;
        for team_i in 0..self.inner.len() {
            for unit_i in 0..self.inner[team_i].len() {
                if self.inner[team_i][unit_i].pos_hex == hex {
                    res = Some([team_i, unit_i]);
                }
            }
        }
        return res;
    }

    pub fn get_unit(&self, id: [usize; 2]) -> &Unit {
        return &self.inner[id[0]][id[1]];
    }
    pub fn get_unit_mut(&mut self, id: [usize; 2]) -> &mut Unit {
        return &mut self.inner[id[0]][id[1]];
    }
}
impl Index<[usize; 2]> for Groups {
    type Output = Unit;

    fn index(&self, index: [usize; 2]) -> &Self::Output {
        return &self.inner[index[0]][index[1]];
    }
}
impl IndexMut<[usize; 2]> for Groups {
    fn index_mut(&mut self, index: [usize; 2]) -> &mut Self::Output {
        return &mut self.inner[index[0]][index[1]];
    }
}
