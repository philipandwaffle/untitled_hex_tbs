use bevy::ecs::message::Message;
use serde::{Deserialize, Serialize};

use crate::{
    actions::resource::{PlayerActions, PlayersActions},
    net::game_state::GameState,
};

#[derive(Message, Debug, Deserialize, Serialize, Clone)]
pub struct NetMessage {
    pub recipient: Recipient,
    pub payload: Payload,
}
impl NetMessage {
    pub fn new(recipient: Recipient, payload: Payload) -> Self {
        return Self { recipient, payload };
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[repr(u32)]
pub enum Recipient {
    AllClients,
    Client(u64),
    Server,
    Internal, // When processing message use this recipient to send message to other internal systems
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[repr(u32)]
pub enum Payload {
    ClientMessage(ClientEv),
    LoadGame(GameState),
    PlayerMessage(PlayerEv),
}

#[derive(Debug, Deserialize, Message, Serialize, Clone)]
#[repr(u32)]
pub enum ClientEv {
    Connect(u64),
    Disconnect(u64),
}

#[derive(Debug, Deserialize, Message, Serialize, Clone)]
#[repr(u32)]
pub enum PlayerEv {
    Turn(PlayerActions),
    Turns(PlayersActions),
}

#[cfg(test)]
mod payload_serde_test {
    use bevy::math::{Vec2, vec2};

    use crate::{
        net::{game_state::GameState, message::Payload},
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
