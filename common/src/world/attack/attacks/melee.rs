use crate::world::{
    attack::{
        applicator::{ApplicatorType, single_target::SingleTarget},
        attacks::{AsAttack, Attack},
        rangefinder::{RangeFinderType, melee::Melee as M},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Melee;

impl AsAttack for Melee {
    fn as_attack(self) -> super::Attack {
        return Attack::new(
            "Melee",
            "Hit something next to you",
            2,
            vec![EffectType::Damage(Damage::new(6))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::Melee(M),
        );
    }
}
