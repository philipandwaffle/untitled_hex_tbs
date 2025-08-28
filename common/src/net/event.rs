use bevy::ecs::event::Event;
use serde::{Deserialize, Serialize};

use crate::net::game_state::GameState;

#[derive(Event, Deserialize, Serialize, Clone)]
pub struct WhisperMessage {
    pub client: Option<u64>,
    pub payload: Payload,
}
impl WhisperMessage {
    pub fn new(client: Option<u64>, payload: Payload) -> Self {
        return Self { client, payload };
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[repr(u32)]
pub enum Payload {
    LoadGame(GameState),
    ClientEvent(ClientEv),
}

#[derive(Debug, Deserialize, Event, Serialize, Clone)]
#[repr(u32)]
pub enum ClientEv {
    Connect(u64),
    Disconnect(u64),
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
