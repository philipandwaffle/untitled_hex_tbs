use bevy::app::{Plugin, Startup};
use bevy::asset::Assets;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::math::vec2;
use bevy::prelude::PluginGroup;
use bevy::window::{Window, WindowMode, WindowPlugin};
use bevy::{DefaultPlugins, app::App, utils::default};

use crate::assets::handles::Handles;
use crate::debug::DebugPlugin;
use crate::highlight::{HighlightMat, HighlightPlugin};
use crate::spawnable::Spawnable;
use crate::state_machine::turn_sm::TurnSMPlugin;
use crate::turn::TurnPlugin;
use crate::ui::turn_ui::TurnUIPlugin;
use crate::world::hex_map::hex::{Hex, HexBundle};
use crate::{assets::handles::HandlesPlugin, panning_cam::PanningCamPlugin, world::WorldPlugin};

mod assets;
mod config;
mod consts;
mod debug;
mod highlight;
mod panning_cam;
mod spawnable;
mod state_machine;
mod turn;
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
                }),
            // TestingPlugin,
            HighlightPlugin,
            // DebugPlugin,
            HandlesPlugin,
            PanningCamPlugin,
            WorldPlugin,
            TurnPlugin,
            TurnSMPlugin,
            TurnUIPlugin,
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
