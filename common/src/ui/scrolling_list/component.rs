use std::{collections::HashMap, hash::Hash};

use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component, Default)]
pub struct ScrollingList<K: Eq + Hash + Copy + Clone> {
    pub inner: HashMap<K, Entity>,
}
