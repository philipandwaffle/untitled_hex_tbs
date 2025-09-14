use std::{collections::HashMap, hash::Hash};

use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component, Default)]
pub struct ScrollingList<K: Eq + Hash + Copy + Clone> {
    pub inner: HashMap<K, Entity>,
}
// impl ScrollingList<usize> {
//     pub fn get_next_key(&self) -> usize {
//         let mut keys = self
//             .inner
//             .keys()
//             .into_iter()
//             .map(|k| *k)
//             .collect::<Vec<usize>>();
//         keys.sort();
//         keys.reverse();

//         let mut start = 0;
//         while !keys.is_empty() {
//             let end = keys.pop().unwrap();
//             for potential_key in start..end {
//                 if !self.inner.contains_key(&potential_key) {
//                     return potential_key;
//                 }
//             }
//             start = end;
//         }
//         return start + 1;
//     }
// }
