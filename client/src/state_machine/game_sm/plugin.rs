use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{event::EventReader, schedule::IntoScheduleConfigs, system::ResMut},
    state::{app::AppExtStates, condition::in_state, state::NextState},
};

use crate::state_machine::{
    game_sm::{
        event::{MultiplayerEv, QuitEv, SettingsEv, StartGameEv},
        state::GameState,
    },
    plugin::SMPlugin,
};

pub struct GameSMPlugin;
impl Plugin for GameSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<GameState>()
            .add_event::<StartGameEv>()
            .add_event::<MultiplayerEv>()
            .add_event::<SettingsEv>()
            .add_event::<QuitEv>()
            .add_systems(PostStartup, Self::finish_loading)
            // .add_systems(Update, Self::in_game.run_if(in_state(GameState::Lobby)));
            .add_systems(
                Update,
                (|ev: EventReader<MultiplayerEv>, states: ResMut<NextState<GameState>>| {
                    SMPlugin::change_state_event(ev, states, GameState::Lobby);
                })
                .run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(
                Update,
                (|ev: EventReader<StartGameEv>, states: ResMut<NextState<GameState>>| {
                    SMPlugin::change_state_event(ev, states, GameState::Game);
                })
                .run_if(in_state(GameState::Lobby)),
            );
    }
}

impl GameSMPlugin {
    pub fn finish_loading(mut next_state: ResMut<NextState<GameState>>) {
        next_state.set(GameState::MainMenu);
    }

    // pub fn in_game(
    //     mut start_game_ev: EventReader<StartGameEv>,
    //     mut next_state: ResMut<NextState<GameState>>,
    // ) {
    //     if !start_game_ev.is_empty() {
    //         start_game_ev.clear();
    //         next_state.set(GameState::Game);
    //     }
    // }
}
