use bevy::color::Color;

use crate::world::{
    attack::{
        applicator::{applicator_type::ApplicatorType, single_target::SingleTarget},
        attacks::attack::Attack,
        post_effect::PostEffect,
        range_finder::{range_finder_type::RangeFinderType, melee::Melee as M},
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
