use bevy::{
    app::{Plugin, PreStartup, Startup},
    color::Color,
    core_pipeline::core_2d::Camera2d,
    ecs::{children, system::Commands},
    prelude::SpawnRelated,
    ui::FlexDirection,
};
use common::ui::{bundle::ContainerBundle, plugin::CommonUIPlugin};

use crate::ui::{
    client_list::plugin::ClientListUIPlugin,
    component::{ClientListRoot, TerminalRoot},
};

pub struct UIPlugin;
impl Plugin for UIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((CommonUIPlugin, ClientListUIPlugin))
            .add_systems(PreStartup, (setup_camera, setup_ui));
    }
}
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
fn setup_ui(mut commands: Commands) {
    let a = 0.2;
    commands.spawn((
        ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Row),
        children![
            (
                ContainerBundle::default()
                    .with_width(80.0)
                    .with_height(100.0)
                    .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
                TerminalRoot
            ),
            (
                ContainerBundle::default()
                    .with_width(20.0)
                    .with_height(100.0)
                    .with_color(Color::hsla(180.0, 0.65, 0.65, a)),
                ClientListRoot
            )
        ],
    ));
}
