use crate::world::{
    attack::{
        applicator::{ApplicatorType, single_target::SingleTarget},
        attacks::{AsAttack, Attack},
        rangefinder::{RangeFinderType, los::LineOfSight},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
};

pub struct Gunshot;

impl AsAttack for Gunshot {
    fn as_attack(self) -> super::Attack {
        return Attack::new(
            "Gunshot",
            "Shoot a target",
            5,
            vec![EffectType::Damage(Damage::new(5))],
            ApplicatorType::SingleTarget(SingleTarget::new(vec![], vec![PropType::Wall])),
            RangeFinderType::LineOfSight(LineOfSight::new(7, 0.1, vec![], vec![PropType::Wall])),
        );
    }
}
