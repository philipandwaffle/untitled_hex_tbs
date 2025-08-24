use crate::{
    attack::{
        applicator::aoe::LOSAOE,
        attacks::{AsAttack, Attack},
        rangefinder::los::LineOfSight,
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
            Box::new(LOSAOE::new(3, 0.1, vec![], vec![PropType::Wall])),
            Box::new(LineOfSight::new(5, 0.1, vec![], vec![PropType::Wall])),
        );
    }
}
