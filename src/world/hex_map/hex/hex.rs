use crate::world::{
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
    pub fn from_env(env_type: EnvType) -> Self {
        return Self {
            env_type,
            props: vec![],
            effects: vec![],
        };
    }

    pub fn apply_effects(&mut self, mut effects: Vec<Box<dyn Effect + Sync + Send>>) {
        self.effects.append(&mut effects);
    }

    pub fn matches_filter(
        &self,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> bool {
        return env_type_filter.contains(&self.env_type)
            || prop_filter.iter().any(|p| self.props.contains(p));
    }
}
