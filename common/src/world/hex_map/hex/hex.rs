use serde::{Deserialize, Serialize};

use crate::world::{
    effect::EffectType,
    hex_map::hex::{env::r#type::EnvType, prop::r#type::PropType},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Hex {
    pub props: Vec<PropType>,
    pub env_type: EnvType,
    pub effects: Vec<EffectType>,
}
impl Hex {
    pub fn with_env(mut self, env_type: EnvType) -> Self {
        self.env_type = env_type;
        return self;
    }
    pub fn with_props(mut self, props: Vec<PropType>) -> Self {
        self.props = props;
        return self;
    }

    pub fn apply_effects(&mut self, mut effects: Vec<EffectType>) {
        self.effects.append(&mut effects);
    }

    pub fn matches_filter(&self, env_filter: &Vec<EnvType>, prop_filter: &Vec<PropType>) -> bool {
        return env_filter.contains(&self.env_type)
            || prop_filter.iter().any(|p| self.props.contains(p));
    }
}
