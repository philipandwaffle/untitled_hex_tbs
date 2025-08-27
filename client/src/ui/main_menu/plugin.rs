use bevy::{
    app::{Plugin, Startup},
    ecs::system::Commands,
};

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_main_menu);
    }
}

fn setup_main_menu(mut commands: Commands) {}
