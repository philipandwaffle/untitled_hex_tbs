use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::system::ResMut,
};
use bevy_renet::{
    RenetClientPlugin,
    netcode::NetcodeClientPlugin,
    renet::{ConnectionConfig, DefaultChannel, RenetClient},
};
use common::net::plugin::CommonNetPlugin;

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((CommonNetPlugin, RenetClientPlugin, NetcodeClientPlugin));

        app.insert_resource(RenetClient::new(ConnectionConfig::default()));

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
