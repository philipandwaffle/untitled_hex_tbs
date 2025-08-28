use std::marker::PhantomData;

use bevy::ecs::{bundle::Bundle, component::Component, entity::Entity, event::Event};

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
}
