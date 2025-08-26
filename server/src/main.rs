use std::{net::UdpSocket, time::SystemTime};

use bevy::{
    DefaultPlugins,
    app::{App, Update},
    ecs::{
        event::EventReader,
        system::{Res, ResMut},
    },
    log::LogPlugin,
    prelude::PluginGroup,
    utils::default,
    window::{Window, WindowMode, WindowPlugin},
};
use bevy_renet::{
    RenetServerPlugin,
    netcode::{NetcodeServerPlugin, NetcodeServerTransport, ServerAuthentication, ServerConfig},
    renet::{ConnectionConfig, DefaultChannel, RenetServer, ServerEvent},
};
use common::{consts::PROTOCOL_ID, net::plugin::CommonNetPlugin};

use crate::{state_machine::plugin::SMPlugin, ui::plugin::UIPlugin};

mod consts;
mod state_machine;
mod ui;

fn main() {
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
        RenetServerPlugin,
        NetcodeServerPlugin,
        CommonNetPlugin,
        SMPlugin,
        UIPlugin,
    ));

    let server_addr = "127.0.0.1:5000";
    app.insert_resource(RenetServer::new(ConnectionConfig::default()));
    app.insert_resource(
        NetcodeServerTransport::new(
            ServerConfig {
                current_time: SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap(),
                max_clients: 64,
                protocol_id: PROTOCOL_ID,
                public_addresses: vec![server_addr.parse().unwrap()],
                authentication: ServerAuthentication::Unsecure,
            },
            UdpSocket::bind(server_addr).unwrap(),
        )
        .unwrap(),
    );

    app.run();
}
