use bevy::{
    app::{Plugin, Update},
    asset::Assets,
    ecs::{
        entity::Entity,
        query::{With, Without},
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Query, Res, ResMut},
    },
    sprite::{Material2dPlugin, MeshMaterial2d},
};

use crate::world::unit::{
    component::UnitMarker,
    group::Groups,
    hud::{
        asset::StatBarMat,
        component::{APBar, HPBar},
    },
    unit::Unit,
};

pub struct UnitHUDPlugin;
impl Plugin for UnitHUDPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(Material2dPlugin::<StatBarMat>::default())
            .add_systems(
                Update,
                update_stat_bars.run_if(resource_changed::<Groups<Unit>>),
            );
    }
}

fn update_stat_bars(
    mut stat_bar_mats: ResMut<Assets<StatBarMat>>,
    units: Query<&UnitMarker>,
    hp_bar: Query<&mut MeshMaterial2d<StatBarMat>, (With<HPBar>, Without<APBar>)>,
    ap_bar: Query<&mut MeshMaterial2d<StatBarMat>, (With<APBar>, Without<HPBar>)>,
    groups: Res<Groups<Unit>>,
    ent_groups: Res<Groups<Entity>>,
) {
    for group_i in 0..groups.inner.len() {
        for unit_i in 0..groups.inner[group_i].len() {
            let unit = groups.get_unit([group_i, unit_i]);
            let unit_ent = ent_groups.get_unit([group_i, unit_i]);

            if let Ok(unit_marker) = units.get(*unit_ent) {
                if let Ok(mesh_mat) = hp_bar.get(unit_marker.hp_bar) {
                    let handle = mesh_mat.0.clone();
                    if let Some(mat) = stat_bar_mats.get_mut(&handle) {
                        mat.percent = unit.cur_hp as f32 / unit.max_hp as f32;
                        println!("aaa");
                    }
                }

                if let Ok(mesh_mat) = ap_bar.get(unit_marker.ap_bar) {
                    let handle = mesh_mat.0.clone();
                    if let Some(mat) = stat_bar_mats.get_mut(&handle) {
                        mat.percent = unit.cur_ap as f32 / unit.max_ap as f32;
                    }
                }
            }
        }
    }
}
