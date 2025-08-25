use bevy::ecs::event::Event;
use serde::{Deserialize, Serialize};

use crate::net::game_state::GameState;

#[derive(Event, Deserialize, Serialize, Clone)]
pub struct WhisperMessage {
    pub client: Option<u64>,
    pub payload: Payload,
}

#[derive(Deserialize, Serialize, Clone)]
pub enum Payload {
    LoadGame(GameState),
}
