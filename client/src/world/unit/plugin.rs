use std::collections::HashMap;

use bevy::{
    app::{Plugin, PostUpdate},
    asset::Assets,
    ecs::{
        children,
        entity::Entity,
        schedule::{
            IntoScheduleConfigs,
            common_conditions::{resource_added, resource_removed},
        },
        system::{Commands, Res, ResMut},
    },
    math::vec2,
    prelude::SpawnRelated,
};
use common::world::{hex_space::HexSpace, unit::group::Groups};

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
        unit_bundle::{UnitRootBundle, UnitSpriteBundle},
    },
};

pub struct UnitPlugin;
impl Plugin for UnitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(UnitHUDPlugin)
            .add_event::<MoveUnitEv>()
            .insert_resource(Groups::<Entity>::default())
            .add_systems(PostUpdate, spawn_units.run_if(resource_added::<HexSpace>))
            .add_systems(
                PostUpdate,
                despawn_units.run_if(resource_removed::<HexSpace>),
            );
    }
}

pub fn spawn_units(
    hex_space: Res<HexSpace>,
    mut group_ents: ResMut<Groups<Entity>>,
    handles: Res<Handles>,
    mut mats: ResMut<Assets<StatBarMat>>,
    mut commands: Commands,
) {
    let mut unit_ents = HashMap::default();
    for (unit_id, unit) in hex_space.groups.inner.iter() {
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
                UnitRootBundle::new(hex_space.ihex_to_pixel(unit.pos), hp_ent, ap_ent, mv_ent),
                children![UnitSpriteBundle::new(unit_id.team_i, &handles)],
            ))
            .add_children(&[hp_ent, ap_ent, mv_ent])
            .id();

        unit_ents.insert(*unit_id, unit_ent);
    }
    group_ents.inner = unit_ents;
}

fn despawn_units(mut commands: Commands, mut group_ents: ResMut<Groups<Entity>>) {
    for (unit_id, unit_ent) in group_ents.inner.iter() {
        commands.entity(*unit_ent).despawn();
    }
    group_ents.inner.clear();
}
