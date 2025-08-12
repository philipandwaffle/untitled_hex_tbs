use crate::world::{
    attack::{
        applicator::{aoe::LOSAOE, single_target::SingleTarget},
        attacks::{AsAttack, Attack},
        rangefinder::melee::Melee as M,
    },
    effect::Damage,
    hex_map::hex::PropType,
};

pub struct Melee;

impl AsAttack for Melee {
    fn as_attack(self) -> super::Attack {
        return Attack::new(
            "Melee",
            "Hit something next to you",
            2,
            vec![Box::new(Damage::new(6))],
            Box::new(SingleTarget::new(vec![], vec![PropType::Wall])),
            Box::new(M),
        );
    }
}
