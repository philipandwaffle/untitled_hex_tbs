use bevy::{app::Plugin, state::app::AppExtStates};

use crate::state_machine::net_ms::state::NetState;

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<NetState>();
    }
}
