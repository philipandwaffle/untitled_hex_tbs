use bevy::{color::Color, math::ivec3};

use crate::world::{
    attack::{
        applicator::{
            applicator_type::ApplicatorType, pattern::Pattern, single_target::SingleTarget,
        },
        attacks::attack::Attack,
        post_effect::PostEffect,
        range_finder::{melee::Melee as M, range_finder_type::RangeFinderType},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Melee {
    ap_cost: u32,
    damage: u32,
}
impl Melee {
    pub fn new(ap_cost: u32, damage: u32) -> Self {
        return Self { ap_cost, damage };
    }
}
impl Into<Attack> for Melee {
    fn into(self) -> Attack {
        return Attack::new(
            "Melee",
            "Hit something next to you",
            self.ap_cost,
            vec![EffectType::Damage(Damage::new(self.damage))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::Melee(M),
            PostEffect::Melee {
                color: Color::hsla(0.0, 0.6, 0.8, 1.0),
            },
        );
    }
}
pub struct Smash {
    ap_cost: u32,
    damage: u32,
}
impl Smash {
    pub fn new(ap_cost: u32, damage: u32) -> Self {
        return Self { ap_cost, damage };
    }
}
impl Into<Attack> for Smash {
    fn into(self) -> Attack {
        return Attack::new(
            "Smash",
            "Smash in a diamond shaped pattern",
            self.ap_cost,
            vec![EffectType::Damage(Damage::new(self.damage))],
            ApplicatorType::Pattern(Pattern::new(
                vec![
                    ivec3(0, 0, 0),
                    ivec3(1, 0, -1),
                    ivec3(0, 1, -1),
                    ivec3(-1, 1, 0),
                ],
                vec![],
                vec![PropType::Wall],
            )),
            RangeFinderType::Melee(M),
            PostEffect::Melee {
                color: Color::hsla(0.0, 0.6, 0.8, 1.0),
            },
        );
    }
}
