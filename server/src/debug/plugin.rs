use bevy::app::Plugin;
use common::{config::master_config::MasterConfig, debug::LoggingSystems};

use crate::state_machine::net_sm::{message::StartGameEv, state::NetState};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let logging_config = app
            .world()
            .get_resource::<MasterConfig>()
            .unwrap()
            .logging
            .server;

        if logging_config.states.net {
            LoggingSystems::register_log_state::<NetState>(app);
        }

        if logging_config.messages.net_sm {
            LoggingSystems::register_log_message::<StartGameEv>(app);
        }
    }
}
