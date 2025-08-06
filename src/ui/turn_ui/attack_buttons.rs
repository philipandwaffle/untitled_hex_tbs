use bevy::{
    app::{Plugin, PostStartup, Update},
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        component::Component,
        entity::Entity,
        event::EventWriter,
        hierarchy::Children,
        query::{Changed, With},
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    ui::{
        Interaction, UiRect, Val,
        widget::{Button, Text, TextUiWriter},
    },
};

use crate::{
    consts::{ACTION_BUTTON_HOVER_COLOR, ACTION_BUTTON_NORMAL_COLOR, ACTION_BUTTON_PRESS_COLOR},
    state_machine::turn_sm::{SelectAttackEv, TurnData},
    ui::{ButtonColors, ButtonContainer, ContainerBundle, TextContainer, turn_ui::is_ui_visible},
    world::unit::group::Groups,
};

pub struct AttackButtonsPlugin;
impl Plugin for AttackButtonsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(PostStartup, setup_attack_buttons)
            // .add_systems(Update, update_attack_text)
            .add_systems(
                Update,
                (select_attack, update_attack_text)
                    .chain()
                    .run_if(is_ui_visible.and(resource_changed::<TurnData>)),
            );
    }
}

fn setup_attack_buttons(mut commands: Commands, root: Query<Entity, With<AttackButtonsRoot>>) {
    if let Ok(r) = root.single() {
        if let Ok(mut c) = commands.get_entity(r) {
            let text_container = ContainerBundle::default()
                .with_width(100.0)
                .with_height(100.0);
            c.with_child((
                ActionButtonBundle::new(0),
                children![
                    TextContainer::from_container(text_container.clone()).with_text("Action 0")
                ],
            ));
            c.with_child((
                ActionButtonBundle::new(1),
                children![
                    TextContainer::from_container(text_container.clone()).with_text("Action 1")
                ],
            ));
            c.with_child((
                ActionButtonBundle::new(2),
                children![
                    TextContainer::from_container(text_container.clone()).with_text("Action 2")
                ],
            ));
        }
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

fn update_attack_text(
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    action_ents: Query<(&ActionButton, &Children)>,
    text_ents: Query<Entity, With<Text>>,
    mut writer: TextUiWriter,
) {
    if let Some(unit_id) = turn_data.unit {
        let unit = groups.get_unit(unit_id);
        let attack_text = unit.get_attack_text();
        for (action_button, children) in action_ents.iter() {
            for text_ent in text_ents.iter_many(children) {
                *writer.text(text_ent, 0) = attack_text[action_button.0 as usize].clone();
            }
        }
    }
}

#[derive(Component)]
pub struct AttackButtonsRoot;

#[derive(Bundle)]
struct ActionButtonBundle {
    action_button: ActionButton,
    container: ButtonContainer,
}
impl ActionButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            action_button: ActionButton(action_index),
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_width(33.3)
                    .with_height(100.0)
                    .with_color(Color::hsla(40.0, 0.65, 0.65, 1.0))
                    .with_border(UiRect::all(Val::Px(10.0)))
                    .with_padding(UiRect::all(Val::Px(10.0))),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(ACTION_BUTTON_NORMAL_COLOR)
                    .with_hover(ACTION_BUTTON_HOVER_COLOR)
                    .with_press(ACTION_BUTTON_PRESS_COLOR),
            ),
        };
    }
}

#[derive(Component)]
struct ActionButton(pub(crate) usize);
