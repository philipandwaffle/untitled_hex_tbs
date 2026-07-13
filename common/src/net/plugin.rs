use bevy::{
    app::{Plugin, Update},
    ecs::{
        message::{MessageReader, MessageWriter},
        schedule::IntoScheduleConfigs,
        schedule::common_conditions::resource_exists,
        system::ResMut,
    },
    log::{trace, warn},
};
use bevy_renet::{RenetClient, RenetServer, renet::DefaultChannel};

use crate::net::message::{ClientEv, NetMessage, Payload, PlayerEv, Recipient};

pub struct ClientNetPlugin;
impl Plugin for ClientNetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<NetMessage>()
            .add_message::<ClientEv>()
            .add_message::<PlayerEv>()
            .add_systems(
                Update,
                (Self::send_message, Self::receive_message).run_if(resource_exists::<RenetClient>),
            );
    }
}
impl ClientNetPlugin {
    // Message server from client
    fn send_message(mut server: ResMut<RenetClient>, mut ev: MessageReader<NetMessage>) {
        for msg in ev.read() {
            if msg.recipient == Recipient::Server {
                trace!("Sending message to server: {msg:?}");
                let message =
                    bincode::serde::encode_to_vec(msg.payload.clone(), bincode::config::standard())
                        .unwrap();
                server.send_message(DefaultChannel::ReliableOrdered, message);
            }
        }
    }

    // Receive message from server
    fn receive_message(mut client: ResMut<RenetClient>, mut ev: MessageWriter<NetMessage>) {
        if let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
            let payload: Payload =
                bincode::serde::decode_from_slice(&message, bincode::config::standard())
                    .unwrap()
                    .0;
            trace!("Received message from server: {:?}", payload);

            ev.write(NetMessage::new(Recipient::Internal, payload));
        }
    }
}

pub struct ServerNetPlugin;
impl Plugin for ServerNetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<NetMessage>()
            .add_message::<PlayerEv>()
            .add_systems(
                Update,
                (Self::send_message, Self::receive_message).run_if(resource_exists::<RenetServer>),
            );
    }
}
impl ServerNetPlugin {
    // Message client from server
    fn send_message(mut server: ResMut<RenetServer>, mut ev: MessageReader<NetMessage>) {
        for msg in ev.read() {
            let message =
                bincode::serde::encode_to_vec(msg.payload.clone(), bincode::config::standard())
                    .unwrap();
            match msg.recipient {
                Recipient::AllClients => {
                    trace!("Sending message to all clients: {msg:?}");
                    server.broadcast_message(DefaultChannel::ReliableOrdered, message);
                }
                Recipient::Client(client_id) => {
                    trace!("Sending message to client {client_id}: {msg:?}");
                    server.send_message(client_id, DefaultChannel::ReliableOrdered, message);
                }
                Recipient::Server => {
                    warn!("Tried to send server message from server, message not processed");
                }
                Recipient::Internal => {
                    // Do nothing
                }
            }
        }
    }

    // Receive message from client
    fn receive_message(mut server: ResMut<RenetServer>, mut ev: MessageWriter<NetMessage>) {
        // Receive message from all clients
        for client_id in server.clients_id() {
            while let Some(message) =
                server.receive_message(client_id, DefaultChannel::ReliableOrdered)
            {
                let payload: Payload =
                    bincode::serde::decode_from_slice(&message, bincode::config::standard())
                        .unwrap()
                        .0;

                trace!("Received message from client {client_id}: {payload:?}");

                ev.write(NetMessage::new(Recipient::Internal, payload));
            }
        }
    }
}
