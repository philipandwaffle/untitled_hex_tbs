use bevy::math::ivec3;

use crate::world::{
    attack::{
        applicator::{ApplicatorType, single_target::SingleTarget},
        attacks::{AsAttack, Attack, grenade::Grenade},
        rangefinder::{RangeFinderType, los::LineOfSight},
    },
    effect::{Damage, EffectType},
    hex_map::hex::prop::r#type::PropType,
    unit::unit::Unit,
};

pub enum UnitClass {
    Grenadier,
}
impl Into<Unit> for UnitClass {
    fn into(self) -> Unit {
        match self {
            UnitClass::Grenadier => {
                return Unit::new(
                    ivec3(0, 0, 0),
                    10,
                    10,
                    10,
                    [
                        Attack::new(
                            "Gunshot",
                            "Shoot a target",
                            5,
                            vec![EffectType::Damage(Damage::new(5))],
                            ApplicatorType::SingleTarget(SingleTarget::new(
                                vec![],
                                vec![PropType::Wall],
                            )),
                            RangeFinderType::LineOfSight(LineOfSight::new(
                                7,
                                0.1,
                                vec![],
                                vec![PropType::Wall],
                            )),
                        ),
                        Grenade.as_attack(),
                        Grenade.as_attack(),
                    ],
                );
            }
        }
    }
}
