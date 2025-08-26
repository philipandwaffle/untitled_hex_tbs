use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{
        children,
        entity::Entity,
        event::EventReader,
        query::With,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    ui::{FlexDirection, Overflow},
};
use common::{
    consts::SCROLL_LINE_HEIGHT,
    ui::bundle::{ContainerBundle, TextContainer},
};

use crate::ui::{
    client_list::{
        bundle::ClientBundle,
        component::ClientList,
        event::{AddClientEv, RemoveClientEv},
    },
    component::ClientListRoot,
};

pub struct ClientListUIPlugin;
impl Plugin for ClientListUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<AddClientEv>()
            .add_event::<RemoveClientEv>()
            .add_systems(Startup, setup_client_list)
            .add_systems(Update, (add_client, remove_client));
    }
}

fn setup_client_list(mut commands: Commands, root: Query<Entity, With<ClientListRoot>>) {
    if let Ok(r) = root.single() {
        if let Ok(mut c) = commands.get_entity(r) {
            c.with_child((
                ContainerBundle::default()
                    .with_height(100.0)
                    .with_width(100.0)
                    .with_flex_dir(FlexDirection::Column),
                children![
                    TextContainer::default().with_text("Client List"),
                    (
                        ClientList::default(),
                        ContainerBundle::default()
                            .with_flex_dir(FlexDirection::Column)
                            .with_overflow(Overflow::scroll_y())
                    )
                ],
            ));
        }
    }
}

fn add_client(
    mut commands: Commands,
    mut client_list: Query<(Entity, &mut ClientList)>,
    mut ev: EventReader<AddClientEv>,
) {
    for client in ev.read() {
        if let Ok((list_ent, mut cl)) = client_list.single_mut() {
            let id = client.id;
            cl.inner.insert(
                id,
                commands
                    .entity(list_ent)
                    .with_child((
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
                    .id(),
            );
        }
    }
}
fn remove_client(
    mut commands: Commands,
    mut client_list: Query<&mut ClientList>,
    mut ev: EventReader<RemoveClientEv>,
) {
    for client in ev.read() {
        if let Ok(mut cl) = client_list.single_mut() {
            if let Some(ent) = cl.inner.remove(&client.id) {
                commands.entity(ent).despawn();
            }
        }
    }
}
