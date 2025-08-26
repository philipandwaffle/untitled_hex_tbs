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

use crate::net::event::WhisperMessage;

pub struct CommonNetPlugin;
impl Plugin for CommonNetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<WhisperMessage>()
            .add_systems(
                Update,
                (server_whisper_message, server_receive_message)
                    .run_if(resource_exists::<RenetServer>),
            )
            .add_systems(
                Update,
                (client_whisper_message, client_receive_message)
                    .run_if(resource_exists::<RenetClient>),
            );
    }
}

// Message client from server
fn server_whisper_message(mut server: ResMut<RenetServer>, mut ev: EventReader<WhisperMessage>) {
    for msg in ev.read() {
        if let Some(client_id) = msg.client {
            server.send_message(
                client_id,
                DefaultChannel::ReliableOrdered,
                bincode::serde::encode_to_vec(msg.payload.clone(), bincode::config::standard())
                    .unwrap(),
            );
        }
    }
}

// Receive message from client
fn server_receive_message(mut server: ResMut<RenetServer>) {
    // Receive message from all clients
    for client_id in server.clients_id() {
        while let Some(message) = server.receive_message(client_id, DefaultChannel::ReliableOrdered)
        {
            info!("{message:?}");
        }
    }
}

// Message server from client
fn client_whisper_message(mut server: ResMut<RenetClient>, mut ev: EventReader<WhisperMessage>) {}

// Receive message from server
fn client_receive_message(mut client: ResMut<RenetClient>, mut ev: EventWriter<WhisperMessage>) {
    if let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
        ev.write(
            bincode::serde::decode_from_slice(&message, bincode::config::standard())
                .unwrap()
                .0,
        );
    }
}
