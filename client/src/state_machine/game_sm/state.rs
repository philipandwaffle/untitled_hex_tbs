use bevy::state::state::States;
use strum_macros::EnumIter;

#[derive(EnumIter, States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    MainMenu,
    ServerList,
    Lobby,
    Settings,
    Game,
}
