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
use common::consts::PROTOCOL_ID;

use crate::ui::plugin::UIPlugin;

mod net;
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

    app.add_systems(
        Update,
        (
            send_message_system,
            receive_message_system,
            handle_events_system,
        ),
    );
    app.run();
}

fn send_message_system(mut server: ResMut<RenetServer>) {
    let channel_id = 0;
    // Send a text message for all clients
    // The enum DefaultChannel describe the channels used by the default configuration
    server.broadcast_message(DefaultChannel::ReliableOrdered, "server message");
}

fn receive_message_system(mut server: ResMut<RenetServer>) {
    // Receive message from all clients
    for client_id in server.clients_id() {
        while let Some(message) = server.receive_message(client_id, DefaultChannel::ReliableOrdered)
        {
            println!("{message:?}");
        }
    }
}

fn handle_events_system(mut server_events: EventReader<ServerEvent>) {
    for event in server_events.read() {
        println!("aaa");
        match event {
            ServerEvent::ClientConnected { client_id } => {
                println!("Client {client_id} connected");
            }
            ServerEvent::ClientDisconnected { client_id, reason } => {
                println!("Client {client_id} disconnected: {reason}");
            }
        }
    }
}
