use bevy::app::Plugin;

use crate::debug::{event::EventDebugPlugin, state::StateDebugPlugin};

mod event;
mod state;

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((EventDebugPlugin, StateDebugPlugin));
    }
}
