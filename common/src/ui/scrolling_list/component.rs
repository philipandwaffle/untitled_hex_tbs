use bevy::{ecs::entity::Entity, platform::collections::HashMap};

pub struct ScrollingList<T> {
    inner: HashMap<T, Entity>,
}
