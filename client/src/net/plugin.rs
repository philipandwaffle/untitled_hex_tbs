use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{
        event::{EventReader, EventWriter},
        system::ResMut,
    },
};
use bevy_renet::{
    RenetClientPlugin,
    netcode::NetcodeClientPlugin,
    renet::{ConnectionConfig, RenetClient},
};
use common::net::{
    event::{Payload, WhisperMessage},
    plugin::ClientNetPlugin,
};

use crate::state_machine::game_sm::event::StartGameEv;

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((ClientNetPlugin, RenetClientPlugin, NetcodeClientPlugin));

        app.insert_resource(RenetClient::new(ConnectionConfig::default()));

        app.add_systems(Update, handle_whisper_messages);
    }
}

fn handle_whisper_messages(
    mut ev: EventReader<WhisperMessage>,
    mut start_game_ev: EventWriter<StartGameEv>,
) {
    for ev in ev.read() {
        let payload = ev.payload.clone();

        match payload {
            Payload::LoadGame(game_state) => {
                start_game_ev.write(StartGameEv::new(game_state));
            }
        }
    }
}
