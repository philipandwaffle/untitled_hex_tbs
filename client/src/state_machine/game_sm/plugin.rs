use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{message::MessageReader, schedule::IntoScheduleConfigs, system::ResMut},
    state::{app::AppExtStates, condition::in_state, state::NextState},
};

use crate::state_machine::{
    game_sm::{
        message::{MultiplayerMsg, QuitMsg, SettingsMsg, SinglePlayerSetupMsg, StartGameMsg},
        state::GameState,
    },
    net_sm::message::DisconnectEv,
    plugin::SMPlugin,
};

pub struct GameSMPlugin;
impl Plugin for GameSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<GameState>()
            .add_message::<StartGameMsg>()
            .add_message::<SinglePlayerSetupMsg>()
            .add_message::<MultiplayerMsg>()
            .add_message::<SettingsMsg>()
            .add_message::<QuitMsg>()
            .add_systems(PostStartup, Self::finish_loading)
            // .add_systems(Update, Self::in_game.run_if(in_state(GameState::Lobby)));
            .add_systems(
                Update,
                (
                    (|ev: MessageReader<SinglePlayerSetupMsg>,
                      states: ResMut<NextState<GameState>>| {
                        SMPlugin::change_state_Message(ev, states, GameState::SinglePlayerSetup);
                    }),
                    (|ev: MessageReader<MultiplayerMsg>, states: ResMut<NextState<GameState>>| {
                        SMPlugin::change_state_Message(ev, states, GameState::Lobby);
                    }),
                )
                    .run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(
                Update,
                (|ev: MessageReader<StartGameMsg>, states: ResMut<NextState<GameState>>| {
                    SMPlugin::change_state_Message(ev, states, GameState::Game);
                })
                .run_if(in_state(GameState::Lobby)),
            )
            .add_systems(
                Update,
                (|ev: MessageReader<DisconnectEv>, states: ResMut<NextState<GameState>>| {
                    SMPlugin::change_state_Message(ev, states, GameState::MainMenu);
                })
                .run_if(in_state(GameState::Lobby)),
            );
    }
}

impl GameSMPlugin {
    pub fn finish_loading(mut next_state: ResMut<NextState<GameState>>) {
        next_state.set(GameState::MainMenu);
    }
}
