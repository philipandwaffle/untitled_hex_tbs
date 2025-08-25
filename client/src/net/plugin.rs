use std::{net::UdpSocket, time::SystemTime, u64};

use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::system::ResMut,
};
use bevy_renet::{
    RenetClientPlugin,
    netcode::{ClientAuthentication, NetcodeClientPlugin, NetcodeClientTransport},
    renet::{ConnectionConfig, DefaultChannel, RenetClient},
};
use common::consts::PROTOCOL_ID;

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((RenetClientPlugin, NetcodeClientPlugin));

        app.insert_resource(RenetClient::new(ConnectionConfig::default()));
        app.insert_resource(
            NetcodeClientTransport::new(
                SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap(),
                ClientAuthentication::Unsecure {
                    protocol_id: PROTOCOL_ID,
                    client_id: 0,
                    server_addr: "127.0.0.1:5000".parse().unwrap(),
                    user_data: None,
                },
                UdpSocket::bind("127.0.0.1:0").unwrap(),
            )
            .unwrap(),
        );

        app.add_systems(PostStartup, send_message_system);
        app.add_systems(Update, receive_message_system);
    }
}

fn send_message_system(mut client: ResMut<RenetClient>) {
    // Send a text message to the server
    client.send_message(DefaultChannel::ReliableOrdered, "server message");
}

fn receive_message_system(mut client: ResMut<RenetClient>) {
    while let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
        println!("{message:?}");
    }
}
