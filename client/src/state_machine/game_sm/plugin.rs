use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{event::EventReader, schedule::IntoScheduleConfigs, system::ResMut},
    state::{app::AppExtStates, condition::in_state, state::NextState},
};

use crate::state_machine::{game_sm::event::StartGameEv, game_sm::state::GameState};

pub struct GameSMPlugin;
impl Plugin for GameSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<GameState>()
            .add_event::<StartGameEv>()
            .add_systems(PostStartup, Self::finish_loading)
            .add_systems(Update, Self::in_game.run_if(in_state(GameState::Lobby)));
    }
}

impl GameSMPlugin {
    pub fn finish_loading(mut next_state: ResMut<NextState<GameState>>) {
        next_state.set(GameState::MainMenu);
    }

    // pub fn finish_loading(mut next_state: ResMut<NextState<GameState>>) {
    //     next_state.set(GameState::MainMenu);
    // }

    pub fn in_game(
        mut start_game_ev: EventReader<StartGameEv>,
        mut next_state: ResMut<NextState<GameState>>,
    ) {
        if !start_game_ev.is_empty() {
            start_game_ev.clear();
            next_state.set(GameState::Game);
        }
    }
}
