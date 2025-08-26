use bevy::{
    asset::Assets,
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::IVec3,
    platform::collections::HashMap,
    transform::components::Transform,
};
use common::world::hex_map::hex_space::HexSpace;

use crate::{
    assets::handles::Handles, highlight::asset::HighlightMat, spawnable::Spawnable,
    world::hex_map::hex::bundle::HexBundle,
};

#[derive(Component)]
pub struct HexEnts {
    pub ents: HashMap<IVec3, Entity>,
}
impl HexEnts {
    pub fn new(ents: HashMap<IVec3, Entity>) -> Self {
        return Self { ents };
    }
}

#[derive(Bundle)]
pub struct HexSpaceBundle {
    marker: HexEnts,
    trans: Transform,
}
impl HexSpaceBundle {
    pub fn new() -> Self {
        return Self {
            marker: HexEnts::new(HashMap::new()),
            trans: Transform::default(),
        };
    }
}

impl Spawnable<(&Handles, &HexSpace, &mut Assets<HighlightMat>)> for HexSpaceBundle {
    fn spawn(
        self,
        commands: &mut Commands,
        args: (&Handles, &HexSpace, &mut Assets<HighlightMat>),
    ) -> Entity {
        let mut me = self;
        let (handles, hex_space, mats) = args;

        // let mut hex_ents = Vec::with_capacity(hex_space.map.data.len());
        let mut hex_ents = HashMap::<IVec3, Entity>::new();

        for (pos, hex) in hex_space.map.inner.iter() {
            hex_ents.insert(
                *pos,
                HexBundle::new(*pos, hex_space.ihex_to_pixel(*pos))
                    .spawn(commands, (handles, mats, hex)),
            );
        }

        me.marker = HexEnts::new(hex_ents.clone());
        return commands
            .spawn(me)
            .add_children(
                hex_ents
                    .values()
                    .cloned()
                    .collect::<Vec<Entity>>()
                    .as_slice(),
            )
            .id();
    }
}
