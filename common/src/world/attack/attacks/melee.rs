use bevy::color::Color;

use crate::world::{
    attack::{
        applicator::{ApplicatorType, single_target::SingleTarget},
        attacks::attack::{AsAttack, Attack},
        rangefinder::{RangeFinderType, melee::Melee as M},
        post_effect::PostEffect,
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Melee;

impl AsAttack for Melee {
    fn as_attack(self) -> Attack {
        return Attack::new(
            "Melee",
            "Hit something next to you",
            2,
            vec![EffectType::Damage(Damage::new(6))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::Melee(M),
            PostEffect::Melee {
                color: Color::hsla(0.0, 0.6, 0.8, 1.0),
            },
        );
    }
}
