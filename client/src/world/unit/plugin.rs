use bevy::{
    app::{Plugin, PostUpdate},
    asset::Assets,
    ecs::{
        children,
        entity::Entity,
        schedule::{
            IntoScheduleConfigs, SystemCondition,
            common_conditions::{resource_added, resource_exists, resource_removed},
        },
        system::{Commands, Res, ResMut},
    },
    math::vec2,
};
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::{
    assets::handles::Handles,
    consts::{AP_FOREGROUND_COLOR, BAR_BACKGROUND_COLOR, HP_FOREGROUND_COLOR, MV_FOREGROUND_COLOR},
    world::unit::{
        hud::{
            asset::StatBarMat,
            bundle::StatBundle,
            component::{APBar, HPBar, MPBar},
            plugin::UnitHUDPlugin,
        },
        message::MoveUnitEv,
        unit_bundle::{UnitRootBundle, UnitSpriteBundle},
    },
};

pub struct UnitPlugin;
impl Plugin for UnitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(UnitHUDPlugin)
            .add_message::<MoveUnitEv>()
            .insert_resource(Groups::<Entity>::default())
            .add_systems(
                PostUpdate,
                spawn_units
                    .run_if(resource_added::<Groups<Unit>>.and_eager(resource_exists::<HexSpace>)),
            )
            .add_systems(
                PostUpdate,
                despawn_units.run_if(
                    resource_removed::<Groups<Unit>>.and_eager(resource_exists::<HexSpace>),
                ),
            );
    }
}

pub fn spawn_units(
    hex_space: Res<HexSpace>,
    groups: Res<Groups<Unit>>,
    mut group_ents: ResMut<Groups<Entity>>,
    handles: Res<Handles>,
    mut mats: ResMut<Assets<StatBarMat>>,
    mut commands: Commands,
) {
    for team_i in 0..groups.inner.len() {
        let mut unit_ents = vec![];
        for unit_i in 0..groups.inner[team_i].len() {
            let hp_ent = commands
                .spawn((
                    StatBundle::new(
                        &handles,
                        &mut mats,
                        vec2(0.0, 2.0),
                        HP_FOREGROUND_COLOR,
                        BAR_BACKGROUND_COLOR,
                    ),
                    HPBar,
                ))
                .id();
            let ap_ent = commands
                .spawn((
                    StatBundle::new(
                        &handles,
                        &mut mats,
                        vec2(0.0, 1.5),
                        AP_FOREGROUND_COLOR,
                        BAR_BACKGROUND_COLOR,
                    ),
                    APBar,
                ))
                .id();

            let mv_ent = commands
                .spawn((
                    StatBundle::new(
                        &handles,
                        &mut mats,
                        vec2(0.0, 1.0),
                        MV_FOREGROUND_COLOR,
                        BAR_BACKGROUND_COLOR,
                    ),
                    MPBar,
                ))
                .id();

            let unit_ent = commands
                .spawn((
                    UnitRootBundle::new(
                        hex_space.ihex_to_pixel(groups.inner[team_i][unit_i].pos),
                        hp_ent,
                        ap_ent,
                        mv_ent,
                    ),
                    children![UnitSpriteBundle::new(team_i, &handles)],
                ))
                .add_children(&[hp_ent, ap_ent, mv_ent])
                .id();

            unit_ents.push(unit_ent);
        }
        group_ents.inner.push(unit_ents);
    }
}

fn despawn_units(mut commands: Commands, mut group_ents: ResMut<Groups<Entity>>) {
    for group in group_ents.inner.iter() {
        for ent in group {
            commands.entity(*ent).despawn();
        }
    }
    group_ents.inner.clear();
}
