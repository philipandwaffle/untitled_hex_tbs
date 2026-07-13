use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

use crate::config::config::ConfigTag;
use my_derive::ConfigTag;

#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy, Resource)]
pub struct MasterConfig {
    pub logging: Logging,
}

#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct Logging {
    pub server: ServerLogging,
    pub client: ClientLogging,
}

#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ClientLogging {
    pub states: ClientStates,
    pub messages: ClientMessages,
}
#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ClientStates {
    pub turn: bool,
    pub game: bool,
    pub net: bool,
    pub world: bool,
}

#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ClientMessages {
    pub highlight: bool,
    pub game_sm: bool,
    pub net_sm: bool,
    pub turn_sm: bool,
    pub world_sm: bool,
}

#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ServerLogging {
    pub states: ServerStates,
    pub messages: ServerMessages,
}
#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ServerStates {
    pub net: bool,
}
#[derive(ConfigTag, Serialize, Deserialize, Clone, Copy)]
pub struct ServerMessages {
    pub net_sm: bool,
}
