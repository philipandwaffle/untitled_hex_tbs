use bevy::{
    app::{App, First, Plugin},
    ecs::{
        children,
        entity::Entity,
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query},
    },
    state::state::OnEnter,
};
use common::ui::{
    bundle::{ButtonContainer, TextContainer},
    plugin::CommonUIPlugin,
};

use crate::{
    consts::END_TURN_BUTTON_COLORS,
    state_machine::{game_sm::state::GameState, turn_sm::message::EndTurnMsg},
    ui::turn_ui::{
        end_turn::component::{EndTurnButton, EndTurnRoot},
        plugin::TurnUIPlugin,
    },
};

pub struct EndTurnPlugin;
impl Plugin for EndTurnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Game),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        )
        .add_systems(
            First,
            CommonUIPlugin::handle_button_press::<EndTurnButton, EndTurnMsg>,
        );
    }
}
impl EndTurnPlugin {
    fn spawn_ui(mut commands: Commands, root: Query<Entity, With<EndTurnRoot>>) {
        if let Ok(root_ent) = root.single() {
            commands.entity(root_ent).with_child((
                (
                    EndTurnButton,
                    ButtonContainer::from_colors(END_TURN_BUTTON_COLORS),
                ),
                children![TextContainer::default().with_text("End Turn")],
            ));
        }
    }
}
