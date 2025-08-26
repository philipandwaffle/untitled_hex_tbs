use bevy::{
    app::{Plugin, PreUpdate, Startup, Update},
    asset::Assets,
    ecs::{
        entity::Entity,
        schedule::{
            Condition, IntoScheduleConfigs,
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
        events::MoveUnitEv,
        hud::{
            asset::StatBarMat,
            bundle::StatBundle,
            component::{APBar, HPBar, MPBar},
            plugin::UnitHUDPlugin,
        },
        unit_bundle::UnitBundle,
    },
};

pub struct UnitPlugin;
impl Plugin for UnitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let foo: Groups<Entity> = Groups::<Entity>::default();
        app.add_plugins(UnitHUDPlugin)
            .add_event::<MoveUnitEv>()
            // .insert_resource(Groups<Entity>::default())
            .add_systems(
                Update,
                (setup_units
                    .run_if(resource_added::<Groups<Unit>>.and(resource_exists::<HexSpace>)),),
            );
    }
}

pub fn setup_units(
    hex_space: Res<HexSpace>,
    groups: Res<Groups<Unit>>,
    mut group_ents: ResMut<Groups<Entity>>,
    handles: Res<Handles>,
    mut mats: ResMut<Assets<StatBarMat>>,
    mut commands: Commands,
) {
    for g in group_ents.inner.iter() {
        for u in g {
            commands.entity(*u).despawn();
        }
    }

    group_ents.inner.clear();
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
                .spawn(UnitBundle::new(
                    hex_space.ihex_to_pixel(groups.inner[team_i][unit_i].pos),
                    hp_ent,
                    ap_ent,
                    mv_ent,
                    &handles,
                ))
                .add_children(&[hp_ent, ap_ent, mv_ent])
                .id();

            unit_ents.push(unit_ent);
        }
        group_ents.inner.push(unit_ents);
    }
}
