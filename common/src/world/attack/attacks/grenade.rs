use crate::world::{
    attack::{
        applicator::{ApplicatorType, aoe::LOSAOE},
        attacks::{AsAttack, Attack},
        rangefinder::{RangeFinderType, los::LineOfSight},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Grenade;

impl AsAttack for Grenade {
    fn as_attack(self) -> super::Attack {
        return Attack::new(
            "Grenade",
            "Throw a grenade whose explosion is blocked by walls",
            5,
            vec![EffectType::Damage(Damage::new(3))],
            ApplicatorType::LOSAOE(LOSAOE::new(3, 0.1, vec![], vec![PropType::Wall])),
            RangeFinderType::LineOfSight(LineOfSight::new(5, 0.1, vec![], vec![PropType::Wall])),
        );
    }
}
