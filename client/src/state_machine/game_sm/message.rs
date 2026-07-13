use bevy::ecs::message::Message;
use common::net::game_state::GameState;

#[derive(Message, Debug)]
pub struct StartGameEv {
    pub inner: GameState,
}
impl StartGameEv {
    pub fn new(inner: GameState) -> Self {
        return Self { inner };
    }
}

#[derive(Message, Default, Debug)]
pub struct SinglePlayerSetupEv;

#[derive(Message, Default, Debug)]
pub struct MultiplayerEv;

#[derive(Message, Debug)]
pub struct SettingsEv;

#[derive(Message, Debug)]
pub struct QuitEv;
