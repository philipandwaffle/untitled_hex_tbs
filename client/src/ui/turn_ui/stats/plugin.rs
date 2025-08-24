use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{
        entity::Entity,
        query::With,
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res},
    },
    ui::widget::TextUiWriter,
};
use common::unit::{group::Groups, unit::Unit};

use crate::{
    state_machine::turn_sm::resource::TurnData,
    ui::{
        bundle::{ContainerBundle, TextContainer},
        turn_ui::{
            plugin::is_ui_visible,
            stats::component::{APText, HPText, StatsRoot},
        },
    },
};

pub struct StatsPlugin;
impl Plugin for StatsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(PostStartup, setup_stats).add_systems(
            Update,
            update_text.run_if(
                is_ui_visible
                    .and(resource_changed::<TurnData>.or(resource_changed::<Groups<Unit>>)),
            ),
        );
    }
}

fn setup_stats(mut commands: Commands, root: Query<Entity, With<StatsRoot>>) {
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
