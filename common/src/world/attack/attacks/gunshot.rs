use bevy::color::Color;

use crate::world::{
    attack::{
        applicator::{applicator_type::ApplicatorType, single_target::SingleTarget},
        attacks::attack::Attack,
        post_effect::PostEffect,
        range_finder::{los::LineOfSight, range_finder_type::RangeFinderType},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Gunshot {
    ap_cost: u32,
    damage: u32,
    range: u32,
}
impl Gunshot {
    pub fn new(ap_cost: u32, damage: u32, range: u32) -> Self {
        return Self {
            ap_cost,
            damage,
            range,
        };
    }
}
impl Into<Attack> for Gunshot {
    fn into(self) -> Attack {
        return Attack::new(
            "Gunshot",
            "Shoot a target",
            self.ap_cost,
            vec![EffectType::Damage(Damage::new(self.damage))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::LineOfSight(LineOfSight::new(
                self.range,
                0.1,
                vec![],
                vec![PropType::Wall],
            )),
            PostEffect::Gunshot {
                color: Color::hsla(60.0, 0.6, 0.6, 1.0),
                speed: 20.0,
                thickness: 0.1,
                length: 1.0,
            },
        );
    }
}
