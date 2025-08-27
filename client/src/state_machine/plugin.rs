use bevy::app::Plugin;

use crate::state_machine::{
    game_sm::plugin::GameSMPlugin, net_sm::plugin::NetSMPlugin, turn_sm::plugin::TurnSMPlugin,
};

pub struct SMPlugin;
impl Plugin for SMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((GameSMPlugin, TurnSMPlugin, NetSMPlugin));
    }
}
