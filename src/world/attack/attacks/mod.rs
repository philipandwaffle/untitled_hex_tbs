use crate::world::{
    attack::{applicator::Applicator, rangefinder::Rangefinder},
    effect::Effect,
    unit::unit::Unit,
};

pub mod grenade;
pub mod gunshot;
pub mod melee;

pub struct Attack {
    pub name: String,
    pub desc: String,
    pub ap_cost: u32,
    pub effects: Vec<Box<dyn Effect + Send + Sync>>,
    pub applicator: Box<dyn Applicator + Send + Sync>,
    pub rangefinder: Box<dyn Rangefinder + Send + Sync>,
}
impl Clone for Attack {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            desc: self.desc.clone(),
            ap_cost: self.ap_cost.clone(),
            effects: self
                .effects
                .iter()
                .map(|e| e.clone_effect())
                .collect::<Vec<Box<dyn Effect + Send + Sync>>>(),
            applicator: self.applicator.clone_applicator(),
            rangefinder: self.rangefinder.clone_rangefinder(),
        }
    }
}
impl Attack {
    pub fn new(
        name: &str,
        desc: &str,
        ap_cost: u32,
        effects: Vec<Box<dyn Effect + Send + Sync>>,
        applicator: Box<dyn Applicator + Send + Sync>,
        rangefinder: Box<dyn Rangefinder + Send + Sync>,
    ) -> Self {
        return Self {
            name: name.to_string(),
            desc: desc.to_string(),
            ap_cost,
            effects,
            applicator,
            rangefinder,
        };
    }

    pub fn usable(&self, unit: &Unit) -> bool {
        return unit.cur_ap < self.get_ap_cost();
    }

    pub fn get_ap_cost(&self) -> u32 {
        return self.ap_cost;
    }
    pub fn get_description(&self) -> &str {
        return &self.desc;
    }
    pub fn get_name(&self) -> &str {
        return &self.name;
    }
}

pub trait AsAttack {
    fn as_attack(self) -> Attack;
}
