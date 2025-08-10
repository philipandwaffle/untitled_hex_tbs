use bevy::{
    DefaultPlugins,
    app::App,
    log::LogPlugin,
    prelude::PluginGroup,
    utils::default,
    window::{Window, WindowMode, WindowPlugin},
};

use crate::{
    assets::handles::HandlesPlugin, config::ConfigPlugin, debug::DebugPlugin,
    highlight::HighlightPlugin, panning_cam::PanningCamPlugin,
    state_machine::turn_sm::TurnSMPlugin, actions::TurnPlugin, ui::UIPlugin, world::WorldPlugin,
};

mod assets;
mod config;
mod consts;
mod debug;
mod highlight;
mod panning_cam;
mod spawnable;
mod state_machine;
mod actions;
mod ui;
mod world;

fn main() {
    App::new()
        .add_plugins((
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
            // TestingPlugin,
            HighlightPlugin,
            DebugPlugin,
            HandlesPlugin,
            PanningCamPlugin,
            WorldPlugin,
            TurnPlugin,
            TurnSMPlugin,
            UIPlugin,
        ))
        .run();
}

// pub struct TestingPlugin;
// impl Plugin for TestingPlugin {
//     fn build(&self, app: &mut App) {
//         app.add_systems(Startup, test);
//     }
// }

// fn test(handles: Res<Handles>, mut mats: ResMut<Assets<HighlightMat>>, mut commands: Commands) {
//     HexBundle::new(
//         &handles,
//         &mut mats,
//         &Hex::from_env(world::hex_map::hex::EnvType::Grass),
//         vec2(0.0, 0.0),
//     )
//     .spawn(&mut commands, ());
//     HexBundle::new(
//         &handles,
//         &mut mats,
//         &Hex::from_env(world::hex_map::hex::EnvType::Grass),
//         vec2(0.0, 20.0),
//     )
//     .spawn(&mut commands, ());
// }
