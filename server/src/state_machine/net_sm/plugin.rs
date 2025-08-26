use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::IntoScheduleConfigs,
        system::{Commands, ResMut},
    },
    log::info,
    math::{IVec3, Vec2, ivec3, vec2},
    state::{app::AppExtStates, condition::in_state},
};
use bevy_renet::renet::{DefaultChannel, RenetServer, ServerEvent};
use common::{
    net::event::WhisperMessage,
    world::{
        attack::attacks::{AsAttack, grenade::Grenade, gunshot::Gunshot, melee::Melee},
        hex_map::{
            hex::{env::r#type::EnvType, hex::Hex, prop::r#type::PropType},
            hex_map::HexMap,
            hex_space::HexSpace,
        },
        unit::{group::Groups, unit::Unit},
    },
};
use rand::random;

use crate::{
    state_machine::net_sm::{resource::ClientList, state::NetState},
    ui::client_list::event::{AddClientEv, RemoveClientEv},
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<NetState>()
            .init_resource::<ClientList>()
            .add_systems(
                Update,
                await_clients.run_if(in_state(NetState::AwaitClients)),
            );
    }
}

fn await_clients(
    mut clients: ResMut<ClientList>,
    mut server_events: EventReader<ServerEvent>,
    mut add_client: EventWriter<AddClientEv>,
    mut remove_client: EventWriter<RemoveClientEv>,
) {
    for event in server_events.read() {
        match event {
            ServerEvent::ClientConnected { client_id } => {
                info!("Client {client_id} connected");

                let group_id = clients.inner.len();
                clients.inner.insert(*client_id, group_id);
                add_client.write(AddClientEv::new(*client_id));
            }
            ServerEvent::ClientDisconnected { client_id, reason } => {
                info!("Client {client_id} disconnected: {reason}");

                clients.inner.remove(client_id);
                remove_client.write(RemoveClientEv::new(*client_id));
            }
        }
    }
}

fn start_game(
    commands: Commands,
    mut clients: ResMut<ClientList>,
    mut server: ResMut<RenetServer>,
    mut server_events: EventReader<ServerEvent>,
    mut message: EventReader<WhisperMessage>,
) {
    let mut hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

    // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
    let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
    for hex in hexes {
        let env_type = if random::<f32>() <= 0.1 {
            EnvType::Water
        } else {
            EnvType::Grass
        };

        let props = if random::<f32>() <= 0.2 {
            vec![PropType::Wall]
        } else {
            vec![]
        };

        hex_space
            .map
            .inner
            .insert(hex, Hex::default().with_env(env_type).with_props(props));
    }

    let groups = Groups::new(vec![vec![
        Unit::new(
            ivec3(-6, 0, 6),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
        Unit::new(
            ivec3(-6, 6, 0),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
    ]]);

    for (client_id, group_id) in clients.inner.iter() {
        server.send_message(
            *client_id,
            DefaultChannel::ReliableOrdered,
            "server message",
        );
    }
}
