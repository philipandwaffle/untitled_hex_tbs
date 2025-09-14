use bevy::{
    app::{Plugin, Update},
    ecs::event::{EventReader, EventWriter},
    log::warn,
};
use bevy_renet::{RenetClientPlugin, netcode::NetcodeClientPlugin};
use common::net::{
    event::{ClientEv, NetMessage, Payload, PlayerEv, Recipient},
    plugin::ClientNetPlugin,
};

use crate::state_machine::{game_sm::event::StartGameEv, turn_sm::event::ApplyPlayerActionsEv};

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((ClientNetPlugin, RenetClientPlugin, NetcodeClientPlugin));
        app.add_systems(Update, handle_server_messages);
    }
}

fn handle_server_messages(
    mut ev: EventReader<NetMessage>,
    mut start_game_ev: EventWriter<StartGameEv>,
    mut client_ev_writer: EventWriter<ClientEv>,
    mut apply_players_actions_ev_writer: EventWriter<ApplyPlayerActionsEv>,
) {
    for ev in ev.read() {
        if ev.recipient != Recipient::Internal {
            continue;
        }

        let payload = ev.payload.clone();
        match payload {
            Payload::ClientEvent(client_event) => {
                client_ev_writer.write(client_event);
            }
            Payload::LoadGame(game_state) => {
                start_game_ev.write(StartGameEv::new(game_state));
            }
            Payload::PlayerEvent(player_ev) => match player_ev {
                PlayerEv::Turn(_) => {
                    warn!("Received PlayerTurn from server, should only receive PlayerTurns");
                }
                PlayerEv::Turns(player_actions) => {
                    apply_players_actions_ev_writer
                        .write(ApplyPlayerActionsEv::new(player_actions.0));
                }
            },
        }
    }
}
