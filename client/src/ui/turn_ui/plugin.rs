use bevy::{
    app::{Plugin, Startup, Update},
    color::Color,
    ecs::{
        children,
        event::EventReader,
        query::With,
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    render::view::{InheritedVisibility, Visibility},
    state::state::{OnEnter, OnExit},
    ui::FlexDirection,
};
use common::ui::{bundle::ContainerBundle, component::BlockMouseClick};

use crate::{
    state_machine::{
        game_sm::state::GameState,
        turn_sm::{event::StartGameEv, resource::TurnData},
    },
    ui::{
        plugin::UIPlugin,
        turn_ui::{
            attack_button::{component::AttackButtonsRoot, plugin::AttackButtonsPlugin},
            component::{TopRowRoot, TurnUIRoot},
            end_turn::{component::EndTurnRoot, plugin::EndTurnPlugin},
            queued_actions::{component::QueuedActionsRoot, plugin::ActionQueuePlugin},
            stats::{component::StatsRoot, plugin::StatsPlugin},
        },
    },
};

pub struct TurnUIPlugin;
impl Plugin for TurnUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((
            StatsPlugin,
            EndTurnPlugin,
            ActionQueuePlugin,
            AttackButtonsPlugin,
        ))
        .add_systems(
            OnExit(GameState::InGame),
            UIPlugin::despawn_root::<TurnUIRoot>,
        )
        .add_systems(OnEnter(GameState::InGame), Self::spawn_ui)
        .add_systems(
            Update,
            Self::toggle_ui_vis.run_if(resource_changed::<TurnData>),
        );
    }
}
impl TurnUIPlugin {
    pub fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Column)
            .with_vis(Visibility::Hidden);

        let top_row_container = (
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(10.0)
                .with_flex_dir(FlexDirection::Row),
            TopRowRoot,
            BlockMouseClick,
        );

        let unit_stats_container = (
            ContainerBundle::default()
                .with_width(80.0)
                .with_height(100.0)
                .with_flex_dir(FlexDirection::Row)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
            StatsRoot,
            BlockMouseClick,
        );

        let end_turn_container = (
            ContainerBundle::default()
                .with_width(20.0)
                .with_height(100.0)
                .with_flex_dir(FlexDirection::Row)
                .with_color(Color::hsla(90.0, 0.65, 0.65, a)),
            EndTurnRoot,
            BlockMouseClick,
        );

        let action_queue_container = (
            ContainerBundle::default()
                .with_width(20.0)
                .with_height(70.0)
                .with_left(80.0)
                .with_flex_dir(FlexDirection::Column)
                .with_color(Color::hsla(180.0, 0.65, 0.65, a)),
            // .with_overflow(Overflow::scroll_y()),
            QueuedActionsRoot,
            BlockMouseClick,
        );

        let attack_container = (
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(20.0)
                .with_flex_dir(FlexDirection::Row)
                .with_color(Color::hsla(270.0, 0.65, 0.65, a)),
            AttackButtonsRoot,
            BlockMouseClick,
        );

        commands.spawn((
            root_container,
            TurnUIRoot,
            children![
                (
                    top_row_container,
                    children![unit_stats_container, end_turn_container]
                ),
                action_queue_container,
                attack_container
            ],
        ));
    }

    pub fn is_ui_visible(ui_root: Query<&InheritedVisibility, With<TurnUIRoot>>) -> bool {
        if let Ok(ui_root) = ui_root.single() {
            return ui_root.get();
        } else {
            return false;
        }
    }

    fn toggle_ui_vis(
        turn_data: Res<TurnData>,
        mut ui_root: Query<&mut Visibility, With<TurnUIRoot>>,
    ) {
        if let Ok(mut root_vis) = ui_root.single_mut() {
            *root_vis = if turn_data.unit.is_some() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}
