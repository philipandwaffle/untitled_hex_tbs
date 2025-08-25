use bevy::app::Plugin;
use common::ui::plugin::CommonUIPlugin;

use crate::ui::turn_ui::plugin::TurnUIPlugin;

pub struct UIPlugin;
impl Plugin for UIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((CommonUIPlugin, TurnUIPlugin));
    }
}
