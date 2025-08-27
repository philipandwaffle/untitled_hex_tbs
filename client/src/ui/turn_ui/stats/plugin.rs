use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{
        entity::Entity,
        query::With,
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    state::state::OnEnter,
    ui::widget::TextUiWriter,
};
use common::ui::bundle::{ContainerBundle, TextContainer};
use common::world::unit::{group::Groups, unit::Unit};

use crate::{
    state_machine::{game_sm::state::GameState, turn_sm::resource::TurnData},
    ui::turn_ui::{
        plugin::TurnUIPlugin,
        stats::component::{APText, HPText, StatsRoot},
    },
};

pub struct StatsPlugin;
impl Plugin for StatsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        )
        .add_systems(
            Update,
            Self::update_text.run_if(
                TurnUIPlugin::is_ui_visible
                    .and(resource_changed::<TurnData>.or(resource_changed::<Groups<Unit>>)),
            ),
        );
    }
}
impl StatsPlugin {
    fn spawn_ui(mut commands: Commands, root: Query<Entity, With<StatsRoot>>) {
        if let Ok(r) = root.single() {
            if let Ok(mut c) = commands.get_entity(r) {
                let stat_container = ContainerBundle::default()
                    .with_width(50.0)
                    .with_height(100.0);

                c.with_child((
                    TextContainer::from_container(stat_container.clone()).with_text("HP: 10"),
                    HPText,
                ));
                c.with_child((
                    TextContainer::from_container(stat_container).with_text("AP: 10"),
                    APText,
                ));
            }
        }
    }

    fn update_text(
        turn_data: Res<TurnData>,
        groups: Res<Groups<Unit>>,
        hp_ents: Query<Entity, With<HPText>>,
        ap_ents: Query<Entity, With<APText>>,
        mut writer: TextUiWriter,
    ) {
        if let Some(unit_id) = turn_data.unit {
            let unit = groups.get_unit(unit_id);
            let hp_text = format!("HP: {}/{}", unit.cur_hp, unit.max_hp);
            let ap_text = format!("AP: {}/{}", unit.cur_ap, unit.max_ap);

            for ent in hp_ents {
                *writer.text(ent, 0) = hp_text.clone();
            }
            for ent in ap_ents {
                *writer.text(ent, 0) = ap_text.clone();
            }
        }
    }
}
