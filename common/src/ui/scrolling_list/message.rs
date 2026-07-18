use std::marker::PhantomData;

use bevy::ecs::{entity::Entity, message::Message};

#[derive(Message)]
pub enum ListItemMsg<K, T> {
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
impl<K, T> ListItemMsg<K, T> {
    pub fn new_add(k: K, ent: Entity) -> Self {
        return Self::Add {
            k,
            ent,
            _marker: PhantomData,
        };
    }

    pub fn new_remove(k: K) -> Self {
        return Self::Remove {
            k: k,
            _marker: PhantomData,
        };
    }
}
