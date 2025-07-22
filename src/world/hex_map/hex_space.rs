use bevy::{
    asset::Assets,
    ecs::{
        bundle::Bundle, component::Component, entity::Entity, resource::Resource, system::Commands,
    },
    math::{IVec3, Vec2, Vec3, ivec3, vec2, vec3},
    platform::collections::HashMap,
    transform::components::Transform,
};

use crate::{
    assets::handles::Handles,
    highlight::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::{
        HexMap,
        hex::{Hex, HexBundle, HexMarker},
    },
};

pub const SQRT_3: f32 = 1.732050807568877293527446341505872367_f32;
const ORIENTATION: [f32; 9] = [
    3.0 * 0.5,
    0.0,
    SQRT_3 * 0.5,
    SQRT_3,
    2.0 / 3.0,
    0.0,
    -1.0 / 3.0,
    SQRT_3 / 3.0,
    0.0,
];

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

        for (pos, hex) in hex_space.map.data.iter() {
            hex_ents.insert(
                *pos,
                HexBundle::new(handles, mats, hex, *pos, hex_space.ihex_to_pixel(*pos))
                    .spawn(commands, ()),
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

#[derive(Resource)]
pub struct HexSpace {
    pub map: HexMap<Hex>,
    pub size: Vec2,
    origin: Vec2,
}
impl HexSpace {
    pub fn new(size: Vec2, origin: Vec2) -> Self {
        return Self {
            map: HexMap::new(),
            size,
            origin,
        };
    }

    pub fn ihex_to_pixel(&self, hex: IVec3) -> Vec2 {
        return self.hex_to_pixel(vec3(hex.x as f32, hex.y as f32, hex.z as f32));
    }
    pub fn hex_to_pixel(&self, hex: Vec3) -> Vec2 {
        let x = (ORIENTATION[0] * hex.x + ORIENTATION[1] * hex.y) * self.size.x;
        let y = (ORIENTATION[2] * hex.x + ORIENTATION[3] * hex.y) * self.size.y;

        return self.origin + vec2(x, y);
    }
    pub fn pixel_to_ihex(&self, pos: Vec2) -> IVec3 {
        let pos = pos;
        let pt = vec2(
            (pos.x - self.origin.x) / self.size.x,
            (pos.y - self.origin.y) / self.size.y,
        );

        let q = ORIENTATION[4] * pt.x + ORIENTATION[5] * pt.y;
        let r = ORIENTATION[6] * pt.x + ORIENTATION[7] * pt.y;

        return Self::round_hex(vec3(q, r, -q - r));
    }

    fn round_hex(hex: Vec3) -> IVec3 {
        let mut x_round = hex.x.round();
        let mut y_round = hex.y.round();
        let mut z_round = hex.z.round();

        let x_diff = (x_round - hex.x).abs();
        let y_diff = (y_round - hex.y).abs();
        let z_diff = (z_round - hex.z).abs();

        if x_diff > y_diff && x_diff > z_diff {
            x_round = -y_round - z_round;
        } else if y_diff > z_diff {
            y_round = -x_round - z_round;
        } else {
            z_round = -x_round - y_round;
        }

        return ivec3(x_round as i32, y_round as i32, z_round as i32);
    }
}
