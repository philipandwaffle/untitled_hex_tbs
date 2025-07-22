use crate::world::unit::unit::Unit;

#[derive(Clone)]
pub struct Damage {
    damage: usize,
}
impl Effect for Damage {
    fn apply(&self, unit: &mut Unit) {
        unit.cur_health -= self.damage;
    }

    fn clone_effect(&self) -> Box<dyn Effect + Sync + Send> {
        return Box::new(self.clone());
    }
}

pub trait Effect {
    fn apply(&self, unit: &mut Unit);
    fn clone_effect(&self) -> Box<dyn Effect + Sync + Send>;
}

pub trait DecayingEffect {
    fn decay(&mut self) -> bool;
}
