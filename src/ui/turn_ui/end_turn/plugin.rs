use bevy::{
    app::{App, Plugin, PostStartup},
    ecs::{
        children,
        entity::Entity,
        query::With,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    text::{JustifyText, TextLayout},
};

use crate::ui::{
    bundle::{ContainerBundle, TextContainer},
    turn_ui::end_turn::{bundle::EndTurnButtonBundle, component::EndTurnRoot},
};

pub struct EndTurnPlugin;
impl Plugin for EndTurnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, setup_end_turn);
    }
}

fn setup_end_turn(mut commands: Commands, root: Query<Entity, With<EndTurnRoot>>) {
    if let Ok(root_ent) = root.single() {
        commands.entity(root_ent).with_child((
            EndTurnButtonBundle::default(),
            children![
                TextContainer::from_container(
                    ContainerBundle::default()
                        .with_width(100.0)
                        .with_height(100.0)
                )
                .with_text("End Turn")
                .with_layout(TextLayout::default().with_justify(JustifyText::Center))
            ],
        ));
    }
}
