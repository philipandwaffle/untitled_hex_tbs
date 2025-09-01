use bevy::{
    ecs::resource::Resource,
    math::{IVec3, Vec2, Vec3, vec2, vec3},
};
use serde::{Deserialize, Serialize};

use crate::{
    actions::queued_actions::QueuedAttack,
    world::{
        attack::applicator::Applicator,
        hex_map::{
            hex::{hex::Hex, hex_extension::CubeHex},
            hex_map::HexMap,
        },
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

#[derive(Debug, Resource, Clone, Serialize, Deserialize)]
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

        return vec3(q, r, -q - r).hex_round();
    }

    pub fn apply_attacks(&mut self, attacks: Vec<QueuedAttack>) {
        for a in attacks {
            a.attack
                .applicator
                .apply_effects(a.attack.effects, a.target, self);
        }
    }
}
