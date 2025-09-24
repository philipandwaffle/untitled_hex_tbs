use serde::{Deserialize, Serialize};

use crate::world::{
    attack::{
        applicator::applicator_type::ApplicatorType, post_effect::PostEffect,
        range_finder::range_finder_type::RangeFinderType,
    },
    effect::EffectType,
    unit::unit::Unit,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Attack {
    pub name: String,
    pub desc: String,
    pub ap_cost: u32,
    pub effects: Vec<EffectType>,
    pub applicator: ApplicatorType,
    pub rangefinder: RangeFinderType,
    pub post_effect: PostEffect,
}
impl Clone for Attack {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            desc: self.desc.clone(),
            ap_cost: self.ap_cost,
            effects: self.effects.iter().map(|e| e.clone()).collect(),
            applicator: self.applicator.clone(),
            rangefinder: self.rangefinder.clone(),
            post_effect: self.post_effect,
        }
    }
}
impl Attack {
    pub fn new(
        name: &str,
        desc: &str,
        ap_cost: u32,
        effects: Vec<EffectType>,
        applicator: ApplicatorType,
        rangefinder: RangeFinderType,
        post_effect: PostEffect,
    ) -> Self {
        return Self {
            name: name.to_string(),
            desc: desc.to_string(),
            ap_cost,
            effects,
            applicator,
            rangefinder,
            post_effect,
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
