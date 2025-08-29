use bevy::ecs::event::Event;
use serde::{Deserialize, Serialize};

use crate::{actions::resource::QueuedActions, net::game_state::GameState};

#[derive(Event, Deserialize, Serialize, Clone)]
pub struct NetMessage {
    pub client: Option<u64>,
    pub payload: Payload,
}
impl NetMessage {
    pub fn new(client: Option<u64>, payload: Payload) -> Self {
        return Self { client, payload };
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[repr(u32)]
pub enum Payload {
    ClientEvent(ClientEv),
    LoadGame(GameState),
    PlayerTurn(PlayerTurn),
    PlayerTurns(Vec<PlayerTurn>),
}

#[derive(Debug, Deserialize, Event, Serialize, Clone)]
#[repr(u32)]
pub enum ClientEv {
    Connect(u64),
    Disconnect(u64),
}

#[derive(Debug, Deserialize, Event, Serialize, Clone)]
pub struct PlayerTurn {
    pub group_id: usize,
    pub actions: QueuedActions,
}
impl PlayerTurn {
    pub fn new(group_id: usize, actions: QueuedActions) -> Self {
        return Self { group_id, actions };
    }
}

#[cfg(test)]
mod payload_serde_test {
    use bevy::math::{Vec2, vec2};

    use crate::{
        net::{event::Payload, game_state::GameState},
        world::{hex_map::hex_space::HexSpace, unit::group::Groups},
    };

    #[test]
    fn encode_decode() {
        let actual = Payload::LoadGame(GameState::new(
            0,
            HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO),
            Groups::new(vec![vec![]]),
        ));

        let encoded =
            bincode::serde::encode_to_vec(actual.clone(), bincode::config::standard()).unwrap();

        let decoded: Payload =
            bincode::serde::decode_from_slice(&encoded, bincode::config::standard())
                .unwrap()
                .0;

        // assert_eq!(actual, decoded);
    }
}
