use bevy::{
    DefaultPlugins,
    app::App,
    log::LogPlugin,
    prelude::PluginGroup,
    utils::default,
    window::{Window, WindowMode, WindowPlugin},
};
use bevy_hanabi::HanabiPlugin;
use common::config::plugin::ConfigPlugin;

use crate::{
    actions::plugin::ActionsPlugin, assets::handles::HandlesPlugin, debug::plugin::LoggerPlugin,
    highlight::plugin::HighlightPlugin, net::plugin::NetPlugin, panning_cam::PanningCamPlugin,
    particle_effects::plugin::ParticleEffectsPlugin, state_machine::plugin::SMPlugin,
    ui::plugin::UIPlugin, world::plugin::WorldPlugin,
};

mod actions;
mod assets;
mod consts;
mod debug;
mod highlight;
mod net;
mod panning_cam;
mod particle_effects;
mod spawnable;
pub mod state_machine;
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
        HanabiPlugin,
        ParticleEffectsPlugin,
        HighlightPlugin,
        LoggerPlugin,
        HandlesPlugin,
        PanningCamPlugin,
        WorldPlugin,
        ActionsPlugin,
        SMPlugin,
        UIPlugin,
    ));

    // Netcode
    app.add_plugins(NetPlugin);

    app.run();
}
