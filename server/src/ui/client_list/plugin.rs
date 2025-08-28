use std::marker::PhantomData;

use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{
        children,
        entity::Entity,
        event::{EventReader, EventWriter},
        query::With,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    ui::{FlexDirection, Overflow},
};
use common::{
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ContainerBundle, TextContainer},
        scrolling_list::{event::ListItemEv, plugin::ScrollingListPlugin},
    },
};

use crate::ui::{
    client_list::{
        bundle::ClientBundle,
        component::ClientListMarker,
        event::{AddClientEv, RemoveClientEv},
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

        app.add_event::<AddClientEv>()
            .add_event::<RemoveClientEv>()
            .add_systems(Update, (add_client, remove_client));
    }
}

// fn setup_client_list(mut commands: Commands, root: Query<Entity, With<ClientListRoot>>) {
//     if let Ok(r) = root.single() {
//         if let Ok(mut c) = commands.get_entity(r) {
//             c.with_child((
//                 ContainerBundle::default()
//                     .with_height(100.0)
//                     .with_width(100.0)
//                     .with_flex_dir(FlexDirection::Column),
//                 children![
//                     TextContainer::default().with_text("Client List"),
//                     (
//                         ClientList::default(),
//                         ContainerBundle::default()
//                             .with_flex_dir(FlexDirection::Column)
//                             .with_overflow(Overflow::scroll_y())
//                     )
//                 ],
//             ));
//         }
//     }
// }

fn add_client(
    mut commands: Commands,
    mut ev: EventReader<AddClientEv>,
    mut list_item_ev: EventWriter<ListItemEv<u64, ClientListRoot>>,
) {
    for client in ev.read() {
        let id = client.id;

        let list_item_ent = commands
            .spawn((
                ClientBundle::new(id),
                children![
                    TextContainer::from_container(
                        ContainerBundle::default()
                            .with_width(100.0)
                            .with_height(100.0)
                    )
                    .with_text(&format!("Client: {id}"))
                ],
            ))
            .id();
        list_item_ev.write(ListItemEv::Add {
            k: client.id,
            ent: list_item_ent,
            _marker: PhantomData,
        });
    }
}
fn remove_client(
    mut remove_client_ev: EventReader<RemoveClientEv>,
    mut list_item_ev: EventWriter<ListItemEv<u64, ClientListRoot>>,
) {
    for client in remove_client_ev.read() {
        list_item_ev.write(ListItemEv::Remove {
            k: client.id,
            _marker: PhantomData,
        });
    }
}
