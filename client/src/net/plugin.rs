use bevy::{
    app::{Plugin, Update},
    ecs::message::{MessageReader, MessageWriter},
    log::warn,
};
use bevy_renet::{RenetClientPlugin, netcode::NetcodeClientPlugin};
use common::net::{
    message::{ClientEv, NetMsg, Payload, PlayerEv, Recipient},
    plugin::ClientNetPlugin,
};

use crate::state_machine::{
    game_sm::message::StartGameMsg, turn_sm::message::ApplyPlayerActionsMsg,
};

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((ClientNetPlugin, RenetClientPlugin, NetcodeClientPlugin));
        app.add_systems(Update, handle_server_messages);
    }
}

fn handle_server_messages(
    mut ev: MessageReader<NetMsg>,
    mut start_game_ev: MessageWriter<StartGameMsg>,
    mut client_ev_writer: MessageWriter<ClientEv>,
    mut apply_players_actions_ev_writer: MessageWriter<ApplyPlayerActionsMsg>,
) {
    for ev in ev.read() {
        if ev.recipient != Recipient::Internal {
            continue;
        }

        let payload = ev.payload.clone();
        match payload {
            Payload::ClientMessage(client_Message) => {
                client_ev_writer.write(client_Message);
            }
            Payload::LoadGame(game_state) => {
                start_game_ev.write(StartGameMsg::new(game_state));
            }
            Payload::PlayerMessage(player_ev) => match player_ev {
                PlayerEv::Turn(_) => {
                    warn!("Received PlayerTurn from server, should only receive PlayerTurns");
                }
                PlayerEv::Turns(player_actions) => {
                    apply_players_actions_ev_writer
                        .write(ApplyPlayerActionsMsg::new(player_actions.0));
                }
            },
        }
    }
}
