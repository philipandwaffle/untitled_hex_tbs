use bevy::app::Plugin;
use serde::{Deserialize, Serialize};

use crate::config::config::{Config, ConfigTag};

pub mod config;
#[derive(Serialize, Deserialize)]
pub struct MasterConfig {}
impl ConfigTag for MasterConfig {}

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
    }
}
