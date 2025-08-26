use bevy::{
    ecs::{component::Component, entity::Entity},
    platform::collections::HashMap,
};

#[derive(Component, Default)]
pub struct ClientList {
    pub inner: HashMap<u64, Entity>,
}

#[derive(Component)]
pub struct ClientMarker {
    pub id: u64,
}
impl ClientMarker {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}
