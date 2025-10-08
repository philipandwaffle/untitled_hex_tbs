use crate::world::attack::attacks::{
    attack::Attack,
    grenade::Grenade,
    gunshot::Gunshot,
    melee::{Melee, Smash},
};

pub enum AttackType {
    Gunshot(Gunshot),
    Grenade(Grenade),
    Melee(Melee),
    Smash(Smash),
}
impl Into<Attack> for AttackType {
    fn into(self) -> Attack {
        return match self {
            AttackType::Gunshot(gunshot) => gunshot.into(),
            AttackType::Grenade(grenade) => grenade.into(),
            AttackType::Melee(melee) => melee.into(),
            AttackType::Smash(smash) => smash.into(),
        };
    }
}
