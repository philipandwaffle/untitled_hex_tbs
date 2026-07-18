use bevy::ecs::message::Message;
use common::net::game_state::GameState;

#[derive(Message, Debug)]
pub struct StartGameMsg {
    pub inner: GameState,
}
impl StartGameMsg {
    pub fn new(inner: GameState) -> Self {
        return Self { inner };
    }
}

#[derive(Message, Default, Debug)]
pub struct SinglePlayerSetupMsg;

#[derive(Message, Default, Debug)]
pub struct MultiplayerMsg;

#[derive(Message, Debug)]
pub struct SettingsMsg;

#[derive(Message, Debug)]
pub struct QuitMsg;
