use bevy::{app::Plugin, state::app::AppExtStates};

use crate::state_machine::game_ms::state::GameState;

pub struct GameSMPlugin;
impl Plugin for GameSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<GameState>();
    }
}
