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

// Systems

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

// use std::{
//     collections::HashMap,
//     error::Error,
//     net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
//     sync::mpsc::{self, Receiver, TryRecvError},
//     thread,
//     time::{Duration, Instant, SystemTime},
// };

// use renet::{ClientId, ConnectionConfig, DefaultChannel, RenetClient, RenetServer, ServerEvent};
// use renet_netcode::{
//     ClientAuthentication, NETCODE_USER_DATA_BYTES, NetcodeClientTransport, NetcodeServerTransport,
//     ServerAuthentication, ServerConfig,
// };

// fn main() -> Result<(), Box<dyn Error>> {
//     println!("This is the server");

//     let mut server = RenetServer::new(ConnectionConfig::default());

//     // Setup transport layer using renet_netcode
//     const SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 5000);
//     let socket: UdpSocket = UdpSocket::bind(SERVER_ADDR).unwrap();
//     let server_config = ServerConfig {
//         current_time: SystemTime::now()
//             .duration_since(SystemTime::UNIX_EPOCH)
//             .unwrap(),
//         max_clients: 64,
//         protocol_id: 0,
//         public_addresses: vec![SERVER_ADDR],
//         authentication: ServerAuthentication::Unsecure,
//     };
//     let mut transport = NetcodeServerTransport::new(server_config, socket).unwrap();

//     // Your gameplay loop
//     loop {
//         let delta_time = Duration::from_millis(16);
//         // Receive new messages and update clients
//         server.update(delta_time);
//         transport.update(delta_time, &mut server)?;

//         // Check for client connections/disconnections
//         while let Some(event) = server.get_event() {
//             match event {
//                 ServerEvent::ClientConnected { client_id } => {
//                     println!("Client {client_id} connected");
//                 }
//                 ServerEvent::ClientDisconnected { client_id, reason } => {
//                     println!("Client {client_id} disconnected: {reason}");
//                 }
//             }
//         }

//         // Receive message from channel
//         for client_id in server.clients_id() {
//             // The enum DefaultChannel describe the channels used by the default configuration
//             while let Some(message) =
//                 server.receive_message(client_id, DefaultChannel::ReliableOrdered)
//             {
//                 println!("received: {message:?}");
//             }
//         }

//         // Send a text message for all clients
//         server.broadcast_message(DefaultChannel::ReliableOrdered, "server message");

//         let client_id: ClientId = 0;
//         // Send a text message for all clients except for Client 0
//         server.broadcast_message_except(
//             client_id,
//             DefaultChannel::ReliableOrdered,
//             "server message",
//         );

//         // Send message to only one client
//         server.send_message(client_id, DefaultChannel::ReliableOrdered, "server message");

//         // Send packets to clients using the transport layer
//         transport.send_packets(&mut server);

//         std::thread::sleep(delta_time); // Running at 60hz
//     }
// }
