use std::{collections::HashMap, f32::consts::PI};

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::applicator::applicator_type::Applicator,
    effect::EffectType,
    hex_filter::HexFilter,
    hex_map::{
        hex::{env::r#type::EnvType, hex_extension::ICubeHex, prop::r#type::PropType},
        hex_map::HexMap,
        hex_space::HexSpace,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pattern: Vec<IVec3>,
    hex_filter: HexFilter,
}
impl Pattern {
    pub fn new(pattern: Vec<IVec3>, env_filter: Vec<EnvType>, prop_filter: Vec<PropType>) -> Self {
        return Self {
            pattern,
            hex_filter: HexFilter::new(env_filter, prop_filter),
        };
    }
}
impl Applicator for Pattern {
    fn get_effected_hexes(
        &self,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &HexSpace,
    ) -> HashMap<IVec3, u32> {
        let dir = hex_space.ihex_to_pixel(target_hex) - hex_space.ihex_to_pixel(source_hex);
        let angle = dir.y.atan2(dir.x);

        let b = PI / 6.0;
        let num_rots = if angle > 4.0 * b {
            5
        } else if angle < 4.0 * b && angle > 2.0 * b {
            0
        } else if angle <= 2.0 * b && angle > 0.0 {
            1
        } else if angle <= 0.0 && angle > -2.0 * b {
            2
        } else if angle <= -2.0 * b && angle > -4.0 * b {
            3
        } else if angle <= -4.0 * b || angle > 4.0 * b {
            4
        } else {
            0
        };
        println!("{}, {}", angle, num_rots);

        return self
            .pattern
            .iter()
            .map(|p| {
                let mut p = p.clone();
                p.hex_rotate(num_rots);
                let t = target_hex + p;

                (t, target_hex.hex_distance(t))
            })
            .collect();
    }

    fn apply_effects(
        &self,
        effects: Vec<EffectType>,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    ) {
        for (hex, _) in self.get_effected_hexes(source_hex, target_hex, hex_space) {
            if let Some(hex) = hex_space.map.get_mut_hex(&hex) {
                hex.apply_effects(effects.iter().map(|e| *e).collect());
            }
        }
    }

    fn as_applicator(&self) -> Box<dyn Applicator> {
        return Box::new(self.clone());
    }
}
