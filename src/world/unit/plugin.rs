use bevy::{
    app::{Plugin, Startup},
    asset::Assets,
    ecs::system::{Commands, Res, ResMut},
    math::{ivec3, vec2},
};

use crate::{
    assets::handles::Handles,
    consts::{AP_FOREGROUND_COLOR, BAR_BACKGROUND_COLOR, HP_FOREGROUND_COLOR, MV_FOREGROUND_COLOR},
    world::{
        attack::attacks::{AsAttack, grenade::Grenade, gunshot::Gunshot, melee::Melee},
        hex_map::hex_space::HexSpace,
        unit::{
            events::MoveUnitEv,
            group::Groups,
            hud::{
                asset::StatBarMat,
                bundle::StatBundle,
                component::{APBar, HPBar, MPBar},
                plugin::UnitHUDPlugin,
            },
            unit::Unit,
            unit_bundle::UnitBundle,
        },
    },
};

pub struct UnitPlugin;
impl Plugin for UnitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let groups = Groups::new(vec![vec![
            Unit::new(
                ivec3(-6, 0, 6),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
            Unit::new(
                ivec3(-6, 6, 0),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
        ]]);
        app.add_plugins(UnitHUDPlugin)
            .add_event::<MoveUnitEv>()
            .insert_resource(groups)
            .add_systems(Startup, setup_units);
    }
}

pub fn setup_units(
    groups: Res<Groups<Unit>>,
    handles: Res<Handles>,
    mut mats: ResMut<Assets<StatBarMat>>,
    hex_space: Res<HexSpace>,
    mut commands: Commands,
) {
    let mut group_ents = vec![];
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
        group_ents.push(unit_ents);
    }

    commands.insert_resource(Groups::new(group_ents));
}
