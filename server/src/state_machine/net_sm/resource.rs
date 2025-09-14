use std::collections::HashMap;

use bevy::ecs::resource::Resource;
use common::actions::resource::PlayerActions;

#[derive(Default, Resource)]
pub struct ClientList {
    pub inner: HashMap<u64, usize>,
}

#[derive(Default, Resource)]
pub struct PlayerList {
    pub inner: Vec<Player>,
}

#[derive(Default, Resource, Clone)]
pub struct Player {
    pub actions: Option<PlayerActions>,
}
impl Player {
    pub fn new() -> Self {
        return Self { actions: None };
    }
}
