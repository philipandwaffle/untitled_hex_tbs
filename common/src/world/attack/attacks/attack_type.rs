use crate::world::attack::attacks::{
    attack::Attack, grenade::Grenade, gunshot::Gunshot, melee::Melee,
};

pub enum AttackType {
    Gunshot(Gunshot),
    Grenade(Grenade),
    Melee(Melee),
}
impl Into<Attack> for AttackType {
    fn into(self) -> Attack {
        return match self {
            AttackType::Gunshot(gunshot) => gunshot.into(),
            AttackType::Grenade(grenade) => grenade.into(),
            AttackType::Melee(melee) => melee.into(),
        };
    }
}
