use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{
        children,
        entity::Entity,
        event::EventWriter,
        hierarchy::Children,
        query::{Changed, With},
        schedule::{Condition, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    prelude::{IntoScheduleConfigs, SpawnRelated},
    ui::{
        Interaction,
        widget::{Button, Text, TextUiWriter},
    },
};
use serde_json::value::Index;

use crate::{
    state_machine::turn_sm::{event::SelectAttackEv, resource::TurnData},
    ui::{
        bundle::{ContainerBundle, TextContainer},
        turn_ui::{
            attack_buttons::{
                bundle::ActionButtonBundle,
                component::{AttackButton, AttackButtonsRoot},
            },
            plugin::is_ui_visible,
        },
    },
    world::unit::group::Groups,
};

pub struct AttackButtonsPlugin;
impl Plugin for AttackButtonsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(PostStartup, setup_attack_buttons)
            .add_systems(Update, select_attack.run_if(is_ui_visible))
            .add_systems(
                Update,
                update_attack_text.run_if(is_ui_visible.and(resource_changed::<TurnData>)),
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
    interactions: Query<(&Interaction, &AttackButton), (Changed<Interaction>, With<Button>)>,
    turn_data: Res<TurnData>,
    mut select_action_ev: EventWriter<SelectAttackEv>,
) {
    for (_, action_button) in interactions
        .iter()
        .filter(|(i, _)| **i == Interaction::Pressed)
    {
        let index = action_button.index;

        if let Some(cur_index) = turn_data.attack {
            if cur_index == index {
                select_action_ev.write(SelectAttackEv::new(None));
                return;
            }
        }

        select_action_ev.write(SelectAttackEv::new(Some(index)));
    }
}

fn update_attack_text(
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    action_ents: Query<(&AttackButton, &Children)>,
    text_ents: Query<Entity, With<Text>>,
    mut writer: TextUiWriter,
) {
    if let Some(unit_id) = turn_data.unit {
        let unit = groups.get_unit(unit_id);
        let attack_text = unit.get_attack_text();
        for (action_button, children) in action_ents.iter() {
            for text_ent in text_ents.iter_many(children) {
                *writer.text(text_ent, 0) = attack_text[action_button.index].clone();
            }
        }
    }
}
