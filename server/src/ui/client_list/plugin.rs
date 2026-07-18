use std::marker::PhantomData;

use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{
        children,
        message::{MessageReader, MessageWriter},
        system::Commands,
    },
};
use common::ui::{
    bundle::TextContainer,
    scrolling_list::{message::ListItemMsg, plugin::ScrollingListPlugin},
};

use crate::ui::{
    client_list::{
        bundle::ClientBundle,
        component::ClientListMarker,
        message::{AddClientMsg, RemoveClientMsg},
    },
    component::ClientListRoot,
};

pub struct ClientListUIPlugin;
impl Plugin for ClientListUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<ClientListRoot, ClientListMarker, u64>(
            app,
            Startup,
            "Client List",
        );

        app.add_message::<AddClientMsg>()
            .add_message::<RemoveClientMsg>()
            .add_systems(Update, (add_client, remove_client));
    }
}

fn add_client(
    mut commands: Commands,
    mut ev: MessageReader<AddClientMsg>,
    mut list_item_ev: MessageWriter<ListItemMsg<u64, ClientListRoot>>,
) {
    for client in ev.read() {
        let id = client.id;

        let list_item_ent = commands
            .spawn((
                ClientBundle::new(id),
                children![TextContainer::default().with_text(&format!("Client: {id}"))],
            ))
            .id();
        list_item_ev.write(ListItemMsg::Add {
            k: client.id,
            ent: list_item_ent,
            _marker: PhantomData,
        });
    }
}
fn remove_client(
    mut remove_client_ev: MessageReader<RemoveClientMsg>,
    mut list_item_ev: MessageWriter<ListItemMsg<u64, ClientListRoot>>,
) {
    for client in remove_client_ev.read() {
        list_item_ev.write(ListItemMsg::new_remove(client.id));
    }
}
