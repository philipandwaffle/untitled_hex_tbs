use bevy::color::Color;

use crate::world::{
    attack::{
        applicator::{aoe::LOSAOE, applicator_type::ApplicatorType},
        attacks::attack::Attack,
        post_effect::PostEffect,
        range_finder::{los::LineOfSight, range_finder_type::RangeFinderType},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Grenade {
    ap_cost: u32,
    damage: u32,
    radius: u32,
    range: u32,
}
impl Grenade {
    pub fn new(ap_cost: u32, damage: u32, radius: u32, range: u32) -> Self {
        return Self {
            ap_cost,
            damage,
            radius,
            range,
        };
    }
}
impl Into<Attack> for Grenade {
    fn into(self) -> Attack {
        return Attack::new(
            "Grenade",
            "Throw a grenade whose explosion is blocked by walls",
            self.ap_cost,
            vec![EffectType::Damage(Damage::new(self.damage))],
            ApplicatorType::LOSAOE(LOSAOE::new(self.radius, 0.1, vec![], vec![PropType::Wall])),
            RangeFinderType::LineOfSight(LineOfSight::new(
                self.range,
                0.1,
                vec![],
                vec![PropType::Wall],
            )),
            PostEffect::Explosive {
                color: Color::hsla(0.0, 0.6, 0.6, 1.0),
                speed: 10.0,
                r: 0.25,
            },
        );
    }
}
