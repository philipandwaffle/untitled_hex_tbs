use crate::world::{
    attack::{
        applicator::{aoe::LOSAOE, single_target::SingleTarget},
        attacks::{AsAttack, Attack},
        rangefinder::los::LineOfSight,
    },
    effect::Damage,
    hex_map::hex::PropType,
};

pub struct Gunshot;

impl AsAttack for Gunshot {
    fn as_attack(self) -> super::Attack {
        return Attack::new(
            "Gunshot",
            "Shoot a target",
            5,
            vec![Box::new(Damage::new(5))],
            Box::new(SingleTarget::new(vec![], vec![PropType::Wall])),
            Box::new(LineOfSight::new(5, 0.1, vec![], vec![PropType::Wall])),
        );
    }
}
