use serde::{Deserialize, Serialize};

use crate::world::unit::unit::Unit;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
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

    fn scale(mut self, scale: f32) -> Self {
        self.damage = (self.damage as f32 / scale) as u32;
        return self;
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EffectType {
    Damage(Damage),
}
impl Effect for EffectType {
    fn apply(&self, unit: &mut Unit) {
        match self {
            EffectType::Damage(damage) => damage.apply(unit),
        }
    }

    fn scale(mut self, scale: f32) -> EffectType {
        match self {
            EffectType::Damage(damage) => self = EffectType::Damage(damage.scale(scale)),
        };
        return self;
    }
}

pub trait Effect {
    fn apply(&self, unit: &mut Unit);
    fn scale(self, scale: f32) -> Self;
}

pub trait DecayingEffect {
    fn decay(&mut self) -> bool;
}
