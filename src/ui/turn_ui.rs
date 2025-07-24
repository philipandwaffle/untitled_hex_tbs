use bevy::{
    app::{Plugin, Startup, Update},
    color::Color,
    ecs::{
        children,
        component::Component,
        query::With,
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    render::view::Visibility,
    ui::{BackgroundColor, FlexDirection, Node, Val},
    utils::default,
};

use crate::{
    state_machine::turn_sm::TurnData,
    ui::{ContainerBundle, TextContainer},
};

pub struct TurnUIPlugin;
impl Plugin for TurnUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn_ui).add_systems(
            Update,
            (toggle_ui_vis, update_text)
                .chain()
                .run_if(resource_changed::<TurnData>),
        );
    }
}

#[derive(Component)]
struct TurnUIRoot;

fn spawn_ui(mut commands: Commands) {
    let a = 0.2;
    let root_container = ContainerBundle::default()
        .with_width(100.0)
        .with_height(100.0)
        .with_flex_dir(FlexDirection::Column);

    let unit_stats_container = ContainerBundle::default()
        .with_width(100.0)
        .with_height(10.0)
        .with_flex_dir(FlexDirection::Row)
        .with_color(Color::hsla(90.0, 0.65, 0.65, a));

    let action_queue_container = ContainerBundle::default()
        .with_width(20.0)
        .with_height(70.0)
        .with_left(80.0)
        .with_color(Color::hsla(180.0, 0.65, 0.65, a));

    let attack_container = ContainerBundle::default()
        .with_width(100.0)
        .with_height(20.0)
        .with_color(Color::hsla(270.0, 0.65, 0.65, a));

    let stat_container = ContainerBundle::default()
        .with_width(50.0)
        .with_height(100.0);

    commands.spawn((
        root_container,
        TurnUIRoot,
        children![
            (
                unit_stats_container,
                children![
                    TextContainer::from_container(stat_container.clone()).with_text("HP: 10"),
                    TextContainer::from_container(stat_container).with_text("AP: 10")
                ]
            ),
            action_queue_container,
            attack_container
        ],
    ));
}

fn update_text(turn_data: Res<TurnData>) {}

fn toggle_ui_vis(turn_data: Res<TurnData>, mut ui_root: Query<&mut Visibility, With<TurnUIRoot>>) {
    if let Ok(mut root_vis) = ui_root.single_mut() {
        *root_vis = if turn_data.selected_unit.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
