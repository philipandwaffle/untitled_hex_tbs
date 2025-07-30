use bevy::{
    app::{Plugin, Startup, Update},
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        component::Component,
        entity::Entity,
        event::EventWriter,
        hierarchy::Children,
        query::{Changed, With, Without},
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    render::view::{InheritedVisibility, Visibility},
    ui::{
        BackgroundColor, FlexDirection, FocusPolicy, Interaction, Node, UiRect, Val,
        widget::{Button, Text, TextUiWriter},
    },
    utils::default,
};

use crate::{
    state_machine::turn_sm::{SelectAttackEv, TurnData},
    ui::{BlockMouseClick, ContainerBundle, TextContainer},
    world::unit::group::Groups,
};

pub struct TurnUIPlugin;
impl Plugin for TurnUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn_ui)
            .add_systems(Update, toggle_ui_vis.run_if(resource_changed::<TurnData>))
            .add_systems(
                Update,
                (update_text, select_attack)
                    .chain()
                    .run_if(is_ui_visible.and(resource_changed::<TurnData>)),
            );
    }
}

#[derive(Component)]
struct TurnUIRoot;

#[derive(Component)]
struct HPText;

#[derive(Component)]
struct APText;

#[derive(Bundle)]
struct ActionButtonBundle {
    action_button: ActionButton,
    button: Button,
    container: ContainerBundle,
}
impl ActionButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            action_button: ActionButton(action_index),
            button: Button,
            container: ContainerBundle::default()
                .with_width(33.3)
                .with_height(100.0)
                .with_color(Color::hsla(40.0, 0.65, 0.65, 1.0))
                .with_border(UiRect::all(Val::Px(10.0)))
                .with_padding(UiRect::all(Val::Px(10.0))),
        };
    }
}

#[derive(Component)]
struct ActionButton(usize);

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
        .with_flex_dir(FlexDirection::Row)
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
                BlockMouseClick,
                children![
                    (
                        TextContainer::from_container(stat_container.clone()).with_text("HP: 10"),
                        HPText
                    ),
                    (
                        TextContainer::from_container(stat_container.clone()).with_text("AP: 10"),
                        APText
                    ),
                ]
            ),
            (action_queue_container, BlockMouseClick,),
            (
                attack_container,
                BlockMouseClick,
                children![
                    (
                        ActionButtonBundle::new(0),
                        children![
                            TextContainer::from_container(stat_container.clone())
                                .with_text("Action 1")
                        ]
                    ),
                    (
                        ActionButtonBundle::new(1),
                        children![
                            TextContainer::from_container(stat_container.clone())
                                .with_text("Action 2")
                        ]
                    ),
                    (
                        ActionButtonBundle::new(2),
                        children![
                            TextContainer::from_container(stat_container.clone())
                                .with_text("Action 3")
                        ]
                    ),
                ]
            )
        ],
    ));
}

fn is_ui_visible(ui_root: Query<&InheritedVisibility, With<TurnUIRoot>>) -> bool {
    if let Ok(ui_root) = ui_root.single() {
        return ui_root.get();
    } else {
        return false;
    }
}

fn update_text(
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    hp_ents: Query<Entity, With<HPText>>,
    ap_ents: Query<Entity, With<APText>>,
    action_ents: Query<(&ActionButton, &Children)>,
    text_ents: Query<Entity, With<Text>>,
    mut writer: TextUiWriter,
) {
    if let Some(unit_index) = turn_data.unit {
        let unit = groups.get_unit(unit_index);
        let hp_text = format!("HP: {}/{}", unit.cur_hp, unit.max_hp);
        let ap_text = format!("HP: {}/{}", unit.cur_ap, unit.max_ap);

        for ent in hp_ents {
            *writer.text(ent, 0) = hp_text.clone();
        }
        for ent in ap_ents {
            *writer.text(ent, 0) = ap_text.clone();
        }

        let attack_text = unit.get_attack_text();
        for (action_button, children) in action_ents.iter() {
            for text_ent in text_ents.iter_many(children) {
                *writer.text(text_ent, 0) = attack_text[action_button.0 as usize].clone();
            }
        }
    }
}

fn toggle_ui_vis(turn_data: Res<TurnData>, mut ui_root: Query<&mut Visibility, With<TurnUIRoot>>) {
    if let Ok(mut root_vis) = ui_root.single_mut() {
        *root_vis = if turn_data.unit.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn select_attack(
    interactions: Query<(&Interaction, &ActionButton), (Changed<Interaction>, With<Button>)>,
    mut select_action_ev: EventWriter<SelectAttackEv>,
) {
    for (interaction, action_button) in interactions.iter() {
        match interaction {
            Interaction::Pressed => {
                select_action_ev.write(SelectAttackEv(action_button.0));
            }
            Interaction::Hovered => {}
            _ => {}
        }
    }
}
