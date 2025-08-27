use bevy::{
    app::{App, First, Plugin, PostStartup},
    ecs::{
        children,
        entity::Entity,
        event::EventWriter,
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    state::state::OnEnter,
    text::{JustifyText, TextLayout},
    ui::Interaction,
};
use common::ui::bundle::{ContainerBundle, TextContainer};

use crate::{
    state_machine::{game_sm::state::GameState, turn_sm::event::EndTurnEv},
    ui::turn_ui::{
        end_turn::{
            bundle::EndTurnButtonBundle,
            component::{EndTurnButton, EndTurnRoot},
        },
        plugin::TurnUIPlugin,
    },
};

pub struct EndTurnPlugin;
impl Plugin for EndTurnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        )
        .add_systems(First, Self::end_turn_button_pressed);
    }
}
impl EndTurnPlugin {
    fn spawn_ui(mut commands: Commands, root: Query<Entity, With<EndTurnRoot>>) {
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
}
