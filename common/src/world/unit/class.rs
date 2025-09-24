use crate::world::{attack::attacks::attack_type::AttackType, unit::unit::Unit};

pub enum UnitClass {
    Warrior,
    Ranger,
    Wizard,
}
impl Into<Unit> for UnitClass {
    fn into(self) -> Unit {
        match self {
            UnitClass::Warrior => todo!(),
            // UnitClass::Warrior => return Unit::new(20, 10, 10, [AttackType::Melee(())]),
            UnitClass::Ranger => todo!(),
            UnitClass::Wizard => todo!(),
        }
    }
}
