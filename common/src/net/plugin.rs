use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
        system::ResMut,
    },
    log::info,
};
use bevy_renet::renet::{DefaultChannel, RenetClient, RenetServer};

use crate::net::event::{ClientEv, NetMessage, Payload, PlayerTurn};

pub struct ClientNetPlugin;
impl Plugin for ClientNetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<NetMessage>()
            .add_event::<ClientEv>()
            .add_event::<PlayerTurn>()
            .add_systems(
                Update,
                (Self::send_message, Self::receive_message).run_if(resource_exists::<RenetClient>),
            );
    }
}
impl ClientNetPlugin {
    // Message server from client
    fn send_message(mut server: ResMut<RenetClient>, mut ev: EventReader<NetMessage>) {
        for msg in ev.read() {
            let message =
                bincode::serde::encode_to_vec(msg.payload.clone(), bincode::config::standard())
                    .unwrap();

            if msg.client.is_none() {
                info!("Sending message to server: {message:?}");
                server.send_message(DefaultChannel::ReliableOrdered, message);
            }
        }
    }

    // Receive message from server
    fn receive_message(mut client: ResMut<RenetClient>, mut ev: EventWriter<NetMessage>) {
        if let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
            let payload: Payload =
                bincode::serde::decode_from_slice(&message, bincode::config::standard())
                    .unwrap()
                    .0;
            info!("Received message from server: {:?}", payload);

            ev.write(NetMessage::new(Some(0), payload));
        }
    }
}

pub struct ServerNetPlugin;
impl Plugin for ServerNetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<NetMessage>()
            .add_event::<PlayerTurn>()
            .add_systems(
                Update,
                (Self::send_message, Self::receive_message).run_if(resource_exists::<RenetServer>),
            );
    }
}
impl ServerNetPlugin {
    // Message client from server
    fn send_message(mut server: ResMut<RenetServer>, mut ev: EventReader<NetMessage>) {
        for msg in ev.read() {
            let message =
                bincode::serde::encode_to_vec(msg.payload.clone(), bincode::config::standard())
                    .unwrap();

            if let Some(client_id) = msg.client {
                info!("Sending message to client {client_id}: {message:?}");
                server.send_message(client_id, DefaultChannel::ReliableOrdered, message);
            } else {
                info!("Sending message to all clients: {message:?}");
                server.broadcast_message(DefaultChannel::ReliableOrdered, message);
            }
        }
    }

    // Receive message from client
    fn receive_message(mut server: ResMut<RenetServer>) {
        // Receive message from all clients
        for client_id in server.clients_id() {
            while let Some(message) =
                server.receive_message(client_id, DefaultChannel::ReliableOrdered)
            {
                info!("Received message from client: {message:?}");
            }
        }
    }
}
