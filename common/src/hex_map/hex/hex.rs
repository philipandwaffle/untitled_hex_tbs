use crate::{
    effect::Effect,
    hex_map::hex::{env::r#type::EnvType, prop::r#type::PropType},
};

#[derive(Default)]
pub struct Hex {
    pub props: Vec<PropType>,
    pub env_type: EnvType,
    pub effects: Vec<Box<dyn Effect + Sync + Send>>,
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

    pub fn apply_effects(&mut self, mut effects: Vec<Box<dyn Effect + Sync + Send>>) {
        self.effects.append(&mut effects);
    }

    pub fn matches_filter(&self, env_filter: &Vec<EnvType>, prop_filter: &Vec<PropType>) -> bool {
        return env_filter.contains(&self.env_type)
            || prop_filter.iter().any(|p| self.props.contains(p));
    }
}
impl Clone for Hex {
    fn clone(&self) -> Self {
        Self {
            props: self.props.clone(),
            env_type: self.env_type.clone(),
            effects: self.effects.iter().map(|e| e.clone_effect()).collect(),
        }
    }
}
