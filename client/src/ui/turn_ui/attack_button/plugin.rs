use bevy::{
    app::{Plugin, Update},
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
    state::state::OnEnter,
    ui::{
        Interaction,
        widget::{Button, Text, TextUiWriter},
    },
};
use common::{
    ui::bundle::TextContainer,
    world::{
        hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::{
    state_machine::{
        game_sm::state::GameState,
        turn_sm::{event::SelectAttackEv, resource::TurnData},
    },
    ui::turn_ui::{
        attack_button::{
            bundle::AttackButtonBundle,
            component::{AttackButton, AttackButtonsRoot},
        },
        plugin::TurnUIPlugin,
    },
};

pub struct AttackButtonsPlugin;
impl Plugin for AttackButtonsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            OnEnter(GameState::Game),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        )
        .add_systems(
            Update,
            Self::select_attack.run_if(TurnUIPlugin::is_ui_visible),
        )
        .add_systems(
            Update,
            Self::update_attack_text
                .run_if(TurnUIPlugin::is_ui_visible.and(resource_changed::<TurnData>)),
        );
    }
}
impl AttackButtonsPlugin {
    fn spawn_ui(mut commands: Commands, root: Query<Entity, With<AttackButtonsRoot>>) {
        if let Ok(r) = root.single() {
            if let Ok(mut c) = commands.get_entity(r) {
                c.with_child((
                    AttackButtonBundle::new(0),
                    children![TextContainer::default().with_text("Action 0")],
                ));
                c.with_child((
                    AttackButtonBundle::new(1),
                    children![TextContainer::default().with_text("Action 1")],
                ));
                c.with_child((
                    AttackButtonBundle::new(2),
                    children![TextContainer::default().with_text("Action 2")],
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

            if let Some(cur_index) = turn_data.attack_i {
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
        hex_space: Res<HexSpace>,
        action_ents: Query<(&AttackButton, &Children)>,
        text_ents: Query<Entity, With<Text>>,
        mut writer: TextUiWriter,
    ) {
        if let Some(unit_id) = turn_data.get_unit_id() {
            let unit = hex_space.groups.get_unit(&unit_id);
            let attack_text = unit.get_attack_text();
            for (action_button, children) in action_ents.iter() {
                for text_ent in text_ents.iter_many(children) {
                    *writer.text(text_ent, 0) = attack_text[action_button.index].clone();
                }
            }
        }
    }
}
