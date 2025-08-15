use bevy::app::Plugin;

use crate::world::hex_map::hex::prop::plugin::PropPlugin;

pub struct HexPlugin;
impl Plugin for HexPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(PropPlugin);
    }
}
