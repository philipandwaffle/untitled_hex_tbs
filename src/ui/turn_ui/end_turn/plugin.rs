use bevy::app::{App, Plugin, PostStartup};

pub struct EndTurnPlugin;
impl Plugin for EndTurnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, setup_end_turn);
    }
}

fn setup_end_turn() {}
