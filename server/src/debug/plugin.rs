use bevy::app::Plugin;
use common::debug::DebugSystems;

use crate::state_machine::net_sm::state::NetState;

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        DebugSystems::register_log_state::<NetState>(app);
    }
}
