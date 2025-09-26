use crate::world::{
    attack::attacks::{
        attack_type::AttackType,
        grenade::Grenade,
        melee::{Melee, Smash},
    },
    unit::unit::Unit,
};

pub enum UnitClass {
    Warrior,
    Ranger,
    Wizard,
}
impl Into<Unit> for UnitClass {
    fn into(self) -> Unit {
        match self {
            UnitClass::Warrior => {
                return Unit::new(
                    20,
                    10,
                    5,
                    [
                        AttackType::Smash(Smash::new(3, 5)).into(),
                        AttackType::Melee(Melee::new(3, 5)).into(),
                        AttackType::Grenade(Grenade::new(3, 5, 3, 5)).into(),
                    ],
                );
            }
            UnitClass::Ranger => todo!(),
            UnitClass::Wizard => todo!(),
        }
    }
}
