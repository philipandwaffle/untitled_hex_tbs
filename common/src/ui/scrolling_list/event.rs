use std::marker::PhantomData;

use bevy::ecs::{entity::Entity, event::Event};

#[derive(Event)]
pub enum ListItemEv<K, T> {
    Add {
        k: K,
        ent: Entity,
        _marker: PhantomData<T>,
    },
    Remove {
        k: K,
        _marker: PhantomData<T>,
    },
    Clear,
}
