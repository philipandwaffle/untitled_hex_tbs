use bevy::app::Plugin;
use common::{config::master_config::MasterConfig, debug::LoggingSystems};

use crate::{
    highlight::event::*,
    state_machine::{
        game_sm::{event::*, state::GameState},
        net_sm::{event::*, state::NetState},
        turn_sm::{event::*, state::TurnState},
        world_sm::{
            event::{FinishedMoveUnitsEv, MoveUnitsEv},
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

        if logging_config.events.highlight {
            LoggingSystems::register_log_event::<ClearLayerEv>(app);
            LoggingSystems::register_log_event::<UpdateHoverEv>(app);
            LoggingSystems::register_log_event::<UpdateTraversableEv>(app);
            LoggingSystems::register_log_event::<UpdateAttackingEv>(app);
            LoggingSystems::register_log_event::<UpdateAttackableEv>(app);
        }
        if logging_config.events.game_sm {
            LoggingSystems::register_log_event::<StartGameEv>(app);
            LoggingSystems::register_log_event::<MultiplayerEv>(app);
            LoggingSystems::register_log_event::<SettingsEv>(app);
            LoggingSystems::register_log_event::<QuitEv>(app);
        }
        if logging_config.events.net_sm {
            LoggingSystems::register_log_event::<ConnectEv>(app);
            LoggingSystems::register_log_event::<DisconnectEv>(app);
        }
        if logging_config.events.turn_sm {
            LoggingSystems::register_log_event::<SelectUnitEv>(app);
            LoggingSystems::register_log_event::<SelectAttackEv>(app);
            LoggingSystems::register_log_event::<EndTurnEv>(app);
            LoggingSystems::register_log_event::<ApplyPlayerActionsEv>(app);
        }
        if logging_config.events.world_sm {
            LoggingSystems::register_log_event::<MoveUnitsEv>(app);
            LoggingSystems::register_log_event::<FinishedMoveUnitsEv>(app);
        }
    }
}
