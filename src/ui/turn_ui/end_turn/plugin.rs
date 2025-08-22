use bevy::{
    app::{App, First, Plugin, PostStartup},
    ecs::{
        children,
        entity::Entity,
        event::EventWriter,
        query::{Changed, With},
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    text::{JustifyText, TextLayout},
    ui::Interaction,
};

use crate::{
    state_machine::turn_sm::event::EndTurnEv,
    ui::{
        bundle::{ContainerBundle, TextContainer},
        turn_ui::end_turn::{
            bundle::EndTurnButtonBundle,
            component::{EndTurnButton, EndTurnRoot},
        },
    },
};

pub struct EndTurnPlugin;
impl Plugin for EndTurnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, setup_end_turn)
            .add_systems(First, end_turn_button_pressed);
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

fn end_turn_button_pressed(
    mut ev: EventWriter<EndTurnEv>,
    interactions: Query<&Interaction, (Changed<Interaction>, With<EndTurnButton>)>,
) {
    for i in interactions {
        match i {
            Interaction::Pressed => {
                ev.write(EndTurnEv);
            }
            _ => {}
        }
    }
}
