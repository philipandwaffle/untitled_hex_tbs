use bevy::{
    app::{Plugin, Update},
    ecs::event::{EventReader, EventWriter},
    log::warn,
};
use bevy_renet::{RenetClientPlugin, netcode::NetcodeClientPlugin};
use common::net::{
    event::{ClientEv, NetMessage, Payload},
    plugin::ClientNetPlugin,
};

use crate::state_machine::{game_sm::event::StartGameEv, turn_sm::event::ApplyPlayerTurnsEv};

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((ClientNetPlugin, RenetClientPlugin, NetcodeClientPlugin));
        app.add_systems(Update, handle_whisper_messages);
    }
}

fn handle_whisper_messages(
    mut ev: EventReader<NetMessage>,
    mut start_game_ev: EventWriter<StartGameEv>,
    mut client_ev: EventWriter<ClientEv>,
    mut apply_player_turns: EventWriter<ApplyPlayerTurnsEv>,
) {
    for ev in ev.read() {
        // If no client, ignore
        if ev.client.is_none() {
            continue;
        }

        let payload = ev.payload.clone();
        match payload {
            Payload::ClientEvent(client_event) => {
                client_ev.write(client_event);
            }
            Payload::LoadGame(game_state) => {
                start_game_ev.write(StartGameEv::new(game_state));
            }
            Payload::PlayerTurn(_) => {
                warn!("Received PlayerTurn from server, should only receive PlayerTurns");
            }
            Payload::PlayerTurns(player_turns) => {
                apply_player_turns.write(ApplyPlayerTurnsEv::new(player_turns));
            }
        }
    }
}
