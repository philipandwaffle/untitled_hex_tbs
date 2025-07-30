use bevy::{
    app::{Plugin, Startup},
    ecs::{
        resource::Resource,
        system::{Commands, Res},
    },
    math::{IVec3, ivec3},
};

use crate::{
    assets::handles::Handles,
    spawnable::Spawnable,
    world::{
        attack::{Grenade, line_of_sight::LOSAOE},
        effect::Damage,
        hex_map::{hex::PropType, hex_space::HexSpace},
        unit::{group::Groups, unit::Unit, unit_bundle::UnitBundle},
    },
};

pub mod events;
pub mod group;
pub mod unit;
mod unit_bundle;

pub struct UnitPlugin;
impl Plugin for UnitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let groups = Groups::new(vec![vec![
            Unit::new(
                ivec3(-6, 0, 6),
                10,
                10,
                [
                    Box::new(LOSAOE::new(
                        "Grenade",
                        "Throw an explosive that is blocked by walls",
                        [Box::new(Damage::new(3))],
                        [Box::new(|x| x)],
                        vec![],
                        vec![PropType::Wall],
                        2,
                        5,
                        2,
                    )),
                    Box::new(Grenade::default()),
                    Box::new(Grenade::default()),
                ],
                0.2,
            ),
            Unit::new(
                ivec3(-6, 6, 0),
                10,
                10,
                [
                    Box::new(Grenade::default()),
                    Box::new(Grenade::default()),
                    Box::new(Grenade::default()),
                ],
                0.2,
            ),
        ]]);
        app.insert_resource(groups)
            .add_systems(Startup, setup_units);
    }
}
pub fn setup_units(
    groups: Res<Groups>,
    hex_space: Res<HexSpace>,
    handles: Res<Handles>,
    mut commands: Commands,
) {
    for team_i in 0..groups.units.len() {
        for unit_i in 0..groups.units[team_i].len() {
            UnitBundle::new(
                &groups.units[team_i][unit_i],
                [team_i, unit_i],
                &hex_space,
                &handles,
            )
            .spawn(&mut commands, ());
        }
    }
}

// #[derive(Resource)]
// pub struct HRLedger {
//     pub units: Vec<Vec<Unit>>,
// }
// impl HRLedger {
//     pub fn new(units: Vec<Vec<Unit>>) -> Self {
//         return Self { units };
//     }

//     pub fn find_unit(&self, hex: IVec3) -> Option<[usize; 2]> {
//         let mut res = None;
//         for team_i in 0..self.units.len() {
//             for unit_i in 0..self.units[team_i].len() {
//                 if self.units[team_i][unit_i].pos_hex == hex {
//                     res = Some([team_i, unit_i]);
//                 }
//             }
//         }
//         return res;
//     }

//     pub fn get_unit(&self, id: [usize; 2]) -> &Unit {
//         return &self.units[id[0]][id[1]];
//     }
// }
