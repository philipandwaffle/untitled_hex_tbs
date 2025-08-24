use bevy::app::Plugin;

use crate::world::{
    data::WorldDataPlugin, hex_map::plugin::HexMapPlugin, unit::plugin::UnitPlugin,
};

// pub mod attack;
pub mod data;
// pub mod effect;
pub mod hex_map;
pub mod unit;

pub struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((HexMapPlugin, WorldDataPlugin, UnitPlugin));
    }
}
