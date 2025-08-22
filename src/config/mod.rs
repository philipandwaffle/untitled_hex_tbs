use bevy::{app::Plugin, ecs::resource::Resource};
use serde::{Deserialize, Serialize};

use crate::config::config::{Config, ConfigTag};

pub mod config;

#[derive(Resource, Serialize, Deserialize, Clone, Copy)]
pub struct MasterConfig {
    pub debug: DebuggerConfig,
}
impl ConfigTag for MasterConfig {}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct DebuggerConfig {
    pub events: Events,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Events {
    pub select_unit_ev: bool,
    pub select_attack_ev: bool,
    pub clear_layer_ev: bool,
    pub update_hover_ev: bool,
    pub update_traversable_ev: bool,
    pub update_attackable_ev: bool,
    pub update_attacking_ev: bool,
    pub queue_movement_ev: bool,
    pub queue_attack_ev: bool,
}
impl ConfigTag for DebuggerConfig {}

pub struct ConfigPlugin {
    config_path: String,
}
impl ConfigPlugin {
    pub fn new(config_dir: &str) -> Self {
        return Self {
            config_path: config_dir.to_string(),
        };
    }
}
impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let cfg = MasterConfig::load_cfg(&self.config_path);
        app.insert_resource(cfg);
    }
}
