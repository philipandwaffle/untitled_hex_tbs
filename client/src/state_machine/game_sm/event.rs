use bevy::ecs::event::Event;
use common::net::game_state::GameState;

#[derive(Event, Debug)]
pub struct StartGameEv {
    pub inner: GameState,
}
impl StartGameEv {
    pub fn new(inner: GameState) -> Self {
        return Self { inner };
    }
}

#[derive(Event, Default, Debug)]
pub struct MultiplayerEv;

#[derive(Event, Debug)]
pub struct SettingsEv;

#[derive(Event, Debug)]
pub struct QuitEv;
