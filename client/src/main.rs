use bevy::{
    DefaultPlugins,
    app::App,
    log::LogPlugin,
    prelude::PluginGroup,
    utils::default,
    window::{Window, WindowMode, WindowPlugin},
};

use crate::{
    actions::plugin::TurnPlugin, assets::handles::HandlesPlugin, config::ConfigPlugin,
    debug::plugin::DebugPlugin, highlight::plugin::HighlightPlugin, net::plugin::NetPlugin,
    panning_cam::PanningCamPlugin, state_machine::turn_sm::plugin::TurnSMPlugin,
    ui::plugin::UIPlugin, world::WorldPlugin,
};

mod actions;
mod assets;
mod config;
mod consts;
mod debug;
mod highlight;
mod net;
mod panning_cam;
mod spawnable;
mod state_machine;
mod ui;
mod world;

fn main() {
    // App
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::RenderCreation::Automatic(
                    bevy::render::settings::WgpuSettings {
                        backends: Some(bevy::render::settings::Backends::VULKAN),
                        ..default()
                    },
                ),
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

    // Game
    app.add_plugins((
        HighlightPlugin,
        DebugPlugin,
        HandlesPlugin,
        PanningCamPlugin,
        WorldPlugin,
        TurnPlugin,
        TurnSMPlugin,
        UIPlugin,
    ));

    // Netcode
    app.add_plugins(NetPlugin);

    app.run();
}
