use bevy::{
    app::{Plugin, Startup},
    ecs::{
        children,
        entity::Entity,
        query::With,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
};
use common::ui::bundle::{ContainerBundle, TextContainer};

use crate::ui::component::ClientListRoot;

pub struct ClientListUIPlugin;
impl Plugin for ClientListUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_client_list);
    }
}

fn setup_client_list(commands: Commands, root: Query<Entity, With<ClientListRoot>>) {
    if let Ok(r) = root.single() {
        if let Ok(mut c) = commands.get_entity(r) {
            c.with_child((
                ContainerBundle::default()
                    .with_height(50.0)
                    .with_flex_dir(FlexDirection::Column),
                children![
                    TextContainer::default().with_text("Client List"),
                    (
                        DequeueMovementButtonBundle::default(),
                        children![TextContainer::default().with_text("Dequeue last movement")]
                    ),
                    (
                        ContainerBundle::default()
                        .with_flex_dir(FlexDirection::Column)
                        .with_overflow(Overflow::scroll_y()))
                ],
            ));

            c.with_child((
                ContainerBundle::default()
                    .with_height(50.0)
                    .with_flex_dir(FlexDirection::Column),
                children![
                    TextContainer::default().with_text("Selected unit's attacks"),
                    (
                        QueuedAttacksRoot::default(),
                        ContainerBundle::default()
                            .with_flex_dir(FlexDirection::Column)
                            .with_overflow(Overflow::scroll_y())
                    )
                ],
            ));
        }
    }
}
