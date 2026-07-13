use bevy::{
    DefaultPlugins,
    app::App,
    log::LogPlugin,
    prelude::PluginGroup,
    utils::default,
    window::{Window, WindowMode, WindowPlugin},
};
use common::config::plugin::ConfigPlugin;

use crate::{
    debug::plugin::DebugPlugin, net::plugin::NetPlugin, state_machine::plugin::SMPlugin,
    ui::plugin::UIPlugin,
};

mod consts;
mod debug;
mod net;
mod state_machine;
mod ui;

fn main() {
    let mut app = App::new();

    app.add_plugins((
        DefaultPlugins
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(
                    bevy::render::settings::WgpuSettings {
                        backends: Some(bevy::render::settings::Backends::VULKAN),
                        ..default()
                    },
                )),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    // mode: WindowMode::BorderlessFullscreen(
                    //     bevy::window::MonitorSelection::Current,
                    // ),
                    mode: WindowMode::Windowed,
                    ..default()
                }),
                ..default()
            })
            .set(LogPlugin {
                level: bevy::log::Level::INFO,
                ..default()
            }),
        ConfigPlugin::new("config.json"),
    ));

    app.add_plugins((NetPlugin, SMPlugin, UIPlugin, DebugPlugin));

    app.run();
}
