use std::fmt::Display;

use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{
        component::Component,
        entity::Entity,
        query::With,
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    text::TextFont,
    ui::{
        AlignItems, FlexDirection, JustifyContent, Node, UiRect, Val,
        widget::{Text, TextUiWriter},
    },
    utils::default,
};

use crate::{
    state_machine::turn_sm::TurnData,
    world::{data::WorldData, unit::group::Groups},
};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_debug).add_systems(
            Update,
            update_debug_text
                .run_if(resource_changed::<WorldData>.or(resource_changed::<TurnData>)),
        );
    }
}

#[derive(Component)]
struct DebugTextBox;

fn setup_debug(mut commands: Commands) {
    // let background_color = Color::hsla(210.0, 1.0, 0.5, 1.0);

    let root_ui_node = commands
        .spawn(Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .id();
    let left_column = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Start,
            flex_grow: 1.,
            margin: UiRect::axes(Val::Px(15.), Val::Px(5.)),
            ..default()
        })
        .with_children(|builder| {
            builder.spawn((
                DebugTextBox,
                Text::new(""),
                TextFont {
                    font_size: 25.0,
                    ..default()
                },
                // BackgroundColor(background_color),
            ));
        })
        .id();

    commands.entity(root_ui_node).add_children(&[left_column]);
}

fn update_debug_text(
    world_data: Res<WorldData>,
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    debug_text: Query<Entity, With<DebugTextBox>>,
    mut writer: TextUiWriter,
) {
    if let Ok(text_ent) = debug_text.single() {
        let mut ledger_str = "".to_string();
        for team_i in 0..groups.units.len() {
            ledger_str += &format!("team: {team_i}");
            for unit_i in 0..groups.units[team_i].len() {
                ledger_str += &format!("\n\tunit_{unit_i}: {}", groups.units[team_i][unit_i]);
            }

            ledger_str += "\n";
        }

        *writer.text(text_ent, 0) = format!(
            "hover_hex: {:?} \nmouse_pos: {:?} \nselected_unit: {:?} \nhr_ledger: {}",
            world_data.prev_hover_hex, world_data.mouse_pos, turn_data.selected_unit, ledger_str
        );
    }
}
