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

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(RenetClient::new(ConnectionConfig::default()));
        app.add_plugins((RenetClientPlugin, NetcodeClientPlugin));
        let authentication = ClientAuthentication::Unsecure {
            server_addr: "127.0.0.1:5000".parse().unwrap(),
            client_id: u64::MAX,
            user_data: None,
            protocol_id: 0,
        };
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let current_time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        let mut transport =
            NetcodeClientTransport::new(current_time, authentication, socket).unwrap();

        app.insert_resource(transport);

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
        // Handle received message
    }
}
