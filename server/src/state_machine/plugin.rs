use bevy::app::Plugin;

use crate::state_machine::net_sm::plugin::NetSMPlugin;

pub struct SMPlugin;
impl Plugin for SMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(NetSMPlugin);
    }
}
