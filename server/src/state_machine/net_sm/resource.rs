use std::collections::HashMap;

use bevy::ecs::resource::Resource;
use common::actions::resource::QueuedActions;

#[derive(Default, Resource)]
pub struct ClientList {
    pub inner: HashMap<u64, usize>,
}

#[derive(Default, Resource)]
pub struct PlayerList {
    pub inner: Vec<Player>,
}

#[derive(Default, Resource)]
pub struct Player {
    pub turn: Option<QueuedActions>,
}
impl Player {
    pub fn new() -> Self {
        return Self { turn: None };
    }
}
