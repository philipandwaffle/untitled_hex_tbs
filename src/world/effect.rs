use std::fmt::Debug;

use crate::world::unit::unit::Unit;

#[derive(Clone)]
pub struct Damage {
    pub damage: u32,
}
impl Damage {
    pub fn new(damage: u32) -> Self {
        return Self { damage };
    }
}
impl Effect for Damage {
    fn apply(&self, unit: &mut Unit) {
        unit.cur_hp -= self.damage;
    }

    fn scale(&self, scale: f32) -> Box<dyn Effect + Sync + Send> {
        let mut me = self.clone();
        me.damage = (me.damage as f32 / scale) as u32;
        return Box::new(me);
    }

    fn clone_effect(&self) -> Box<dyn Effect + Sync + Send> {
        return Box::new(self.clone());
    }
}

pub trait Effect {
    fn apply(&self, unit: &mut Unit);
    fn scale(&self, scale: f32) -> Box<dyn Effect + Sync + Send>;
    fn clone_effect(&self) -> Box<dyn Effect + Sync + Send>;
}
impl Debug for dyn Effect + Send + Sync {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "You're cooked, get better at rust if you see this")
    }
}

pub trait DecayingEffect {
    fn decay(&mut self) -> bool;
}
