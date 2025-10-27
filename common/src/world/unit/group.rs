use std::{
    collections::HashMap,
    ops::{Index, IndexMut},
};

use bevy::{ecs::resource::Resource, math::IVec3};
use serde::{Deserialize, Serialize};

use crate::world::unit::{unit::Unit, unit_id::UnitId};

#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
pub struct Groups<T> {
    pub inner: HashMap<UnitId, T>,
}
impl Groups<Unit> {
    pub fn find_unit_id(&self, hex: IVec3) -> Option<UnitId> {
        for (unit_id, unit) in self.inner.iter() {
            if unit.pos == hex {
                return Some(*unit_id);
            }
        }
        return None;
    }

    pub fn find_unit_i(&self, hex: IVec3) -> Option<usize> {
        if let Some(unit_id) = self.find_unit_id(hex) {
            return Some(unit_id.unit_i);
        } else {
            return None;
        }
    }

    pub fn apply_effects(&mut self) -> Vec<UnitId> {
        let mut dead_units = vec![];
        for (unit_id, unit) in self.inner.iter_mut() {
            unit.apply_effects();
            if unit.is_dead() {
                dead_units.push(*unit_id);
            }
        }
        return dead_units;
    }
}

impl<T> Default for Groups<T> {
    fn default() -> Self {
        Self {
            inner: HashMap::default(),
        }
    }
}
impl<T> Groups<T> {
    pub fn new(groups: HashMap<UnitId, T>) -> Self {
        return Self { inner: groups };
    }

    pub fn get_unit(&self, id: &UnitId) -> &T {
        return &self.inner[id];
    }
    pub fn get_unit_mut(&mut self, id: &UnitId) -> &mut T {
        return self.inner.get_mut(id).unwrap();
    }
}
// impl<T> Index<[usize; 2]> for Groups<T> {
//     type Output = T;

//     fn index(&self, index: [usize; 2]) -> &Self::Output {
//         return &self.inner[index[0]][index[1]];
//     }
// }
// impl<T> IndexMut<[usize; 2]> for Groups<T> {
//     fn index_mut(&mut self, index: [usize; 2]) -> &mut Self::Output {
//         return &mut self.inner[index[0]][index[1]];
//     }
// }
