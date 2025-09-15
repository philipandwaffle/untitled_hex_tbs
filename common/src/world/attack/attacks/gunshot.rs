use bevy::color::Color;

use crate::world::{
    attack::{
        applicator::{ApplicatorType, single_target::SingleTarget},
        attacks::attack::{AsAttack, Attack},
        rangefinder::{RangeFinderType, los::LineOfSight},
        visual_type::VisualType,
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Gunshot;

impl AsAttack for Gunshot {
    fn as_attack(self) -> Attack {
        return Attack::new(
            "Gunshot",
            "Shoot a target",
            5,
            vec![EffectType::Damage(Damage::new(5))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::LineOfSight(LineOfSight::new(7, 0.1, vec![], vec![PropType::Wall])),
            VisualType::Gunshot {
                color: Color::hsla(60.0, 0.6, 0.6, 1.0),
                speed: 20.0,
                thickness: 0.1,
                length: 1.0,
            },
        );
    }
}
