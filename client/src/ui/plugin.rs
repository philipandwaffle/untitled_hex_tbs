use bevy::{
    app::Plugin,
    ecs::{
        component::Component,
        entity::Entity,
        query::With,
        system::{Commands, Query},
    },
};
use common::ui::plugin::CommonUIPlugin;

use crate::ui::{
    lobby::plugin::LobbyPlugin, main_menu::plugin::MainMenuPlugin,
    single_player::plugin::SinglePlayerPlugin, turn_ui::plugin::TurnUIPlugin,
};

pub struct UIPlugin;
impl Plugin for UIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((
            CommonUIPlugin,
            MainMenuPlugin,
            SinglePlayerPlugin,
            LobbyPlugin,
            TurnUIPlugin,
        ));
    }
}
impl UIPlugin {
    pub fn despawn_root<C: Component>(mut commands: Commands, q: Query<Entity, With<C>>) {
        if let Ok(ent) = q.single() {
            commands.entity(ent).despawn();
        }
    }
}
