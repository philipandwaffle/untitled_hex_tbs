use bevy::app::Plugin;
use common::{config::master_config::MasterConfig, debug::LoggingSystems};

use crate::{
    highlight::message::*,
    state_machine::{
        game_sm::{message::*, state::GameState},
        net_sm::{message::*, state::NetState},
        turn_sm::{message::*, state::TurnState},
        world_sm::{
            message::{FinishedMoveUnitsEv, MoveUnitsEv},
            state::WorldState,
        },
    },
};

pub struct LoggerPlugin;
impl Plugin for LoggerPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let logging_config = app
            .world()
            .get_resource::<MasterConfig>()
            .unwrap()
            .logging
            .client;

        if logging_config.states.turn {
            LoggingSystems::register_log_state::<TurnState>(app);
        }
        if logging_config.states.game {
            LoggingSystems::register_log_state::<GameState>(app);
        }
        if logging_config.states.net {
            LoggingSystems::register_log_state::<NetState>(app);
        }
        if logging_config.states.world {
            LoggingSystems::register_log_state::<WorldState>(app);
        }

        if logging_config.messages.highlight {
            LoggingSystems::register_log_message::<ClearLayerEv>(app);
            LoggingSystems::register_log_message::<UpdateHoverEv>(app);
            LoggingSystems::register_log_message::<UpdateTraversableEv>(app);
            LoggingSystems::register_log_message::<UpdateAttackingEv>(app);
            LoggingSystems::register_log_message::<UpdateAttackableEv>(app);
        }
        if logging_config.messages.game_sm {
            LoggingSystems::register_log_message::<StartGameEv>(app);
            LoggingSystems::register_log_message::<MultiplayerEv>(app);
            LoggingSystems::register_log_message::<SettingsEv>(app);
            LoggingSystems::register_log_message::<QuitEv>(app);
        }
        if logging_config.messages.net_sm {
            LoggingSystems::register_log_message::<ConnectEv>(app);
            LoggingSystems::register_log_message::<DisconnectEv>(app);
        }
        if logging_config.messages.turn_sm {
            LoggingSystems::register_log_message::<SelectUnitEv>(app);
            LoggingSystems::register_log_message::<SelectAttackEv>(app);
            LoggingSystems::register_log_message::<EndTurnEv>(app);
            LoggingSystems::register_log_message::<ApplyPlayerActionsEv>(app);
        }
        if logging_config.messages.world_sm {
            LoggingSystems::register_log_message::<MoveUnitsEv>(app);
            LoggingSystems::register_log_message::<FinishedMoveUnitsEv>(app);
        }
    }
}
