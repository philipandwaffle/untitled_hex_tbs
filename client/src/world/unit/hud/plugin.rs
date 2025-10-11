use bevy::{
    app::{Plugin, PostUpdate},
    asset::Assets,
    ecs::{
        entity::Entity,
        schedule::{
            Condition, IntoScheduleConfigs,
            common_conditions::{resource_changed, resource_exists},
        },
        system::{Query, Res, ResMut},
    },
    sprite::{Material2dPlugin, MeshMaterial2d},
};
use common::world::{
    hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::{
    state_machine::turn_sm::resource::TurnData,
    world::unit::{component::UnitRoot, hud::asset::StatBarMat},
};

pub struct UnitHUDPlugin;
impl Plugin for UnitHUDPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(Material2dPlugin::<StatBarMat>::default())
            .add_systems(
                PostUpdate,
                update_stat_bars.run_if(
                    resource_exists::<HexSpace>
                        .and(resource_changed::<HexSpace>.or(resource_changed::<TurnData>)),
                ),
            );
    }
}

fn update_stat_bars(
    mut stat_bar_mats: ResMut<Assets<StatBarMat>>,
    units: Query<&UnitRoot>,
    mut stat_bars: Query<&mut MeshMaterial2d<StatBarMat>>,
    hex_space: Res<HexSpace>,
    ent_groups: Res<Groups<Entity>>,
) {
    if ent_groups.inner.is_empty() {
        return;
    }

    for group_i in 0..hex_space.groups.inner.len() {
        for unit_i in 0..hex_space.groups.inner[group_i].len() {
            let unit = hex_space.groups.get_unit(&[group_i, unit_i]);
            let unit_ent = ent_groups.get_unit(&[group_i, unit_i]);

            if let Ok(unit_marker) = units.get(*unit_ent) {
                // hp
                set_stat_bar_percentage(
                    unit.cur_hp as f32 / unit.max_hp as f32,
                    unit_marker.hp_bar,
                    &mut stat_bars,
                    &mut stat_bar_mats,
                );

                // ap
                set_stat_bar_percentage(
                    unit.cur_ap as f32 / unit.max_ap as f32,
                    unit_marker.ap_bar,
                    &mut stat_bars,
                    &mut stat_bar_mats,
                );

                // mp
                set_stat_bar_percentage(
                    unit.cur_mp as f32 / unit.max_mp as f32,
                    unit_marker.mv_bar,
                    &mut stat_bars,
                    &mut stat_bar_mats,
                );
            }
        }
    }
}

fn set_stat_bar_percentage(
    percent: f32,
    stat_bar_ent: Entity,
    q: &mut Query<&mut MeshMaterial2d<StatBarMat>>,
    stat_bar_mats: &mut Assets<StatBarMat>,
) {
    if let Ok(mesh_mat) = q.get(stat_bar_ent) {
        if let Some(mat) = stat_bar_mats.get_mut(&mesh_mat.0) {
            mat.percent = percent;
        }
    }
}
