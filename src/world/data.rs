use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::EventWriter,
        query::With,
        resource::Resource,
        system::{Query, Res, ResMut},
    },
    input::{ButtonInput, mouse::MouseButton},
    math::{IVec3, Vec2},
    render::{camera::Camera, view::Visibility},
    transform::components::GlobalTransform,
    ui::{ComputedNode, Node},
    window::{PrimaryWindow, Window},
};

use crate::{
    highlight::UpdateHighlightsEv,
    panning_cam::PanningCam,
    ui::BlockMouseClick,
    world::{hex_map::hex_space::HexSpace, unit::group::Groups},
};

pub struct WorldDataPlugin;
impl Plugin for WorldDataPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(WorldData::default())
            .add_systems(Update, update_world_data);
    }
}
fn update_world_data(
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform), With<PanningCam>>,
    node_query: Query<(&ComputedNode, &GlobalTransform, &Visibility), With<BlockMouseClick>>,
    mut world_data: ResMut<WorldData>,
    hex_space: Res<HexSpace>,
    mut update_event: EventWriter<UpdateHighlightsEv>,
) {
    let mut new_hover_hex = None;
    let mut new_mouse_pos = None;

    // This is criminal nesting
    if let Ok(w) = window.single() {
        if let Ok((cam, cam_trans)) = cam.single() {
            if let Some(cursor_pos) = w.cursor_position() {
                if let Ok(hover_pos) = cam
                    .viewport_to_world(cam_trans, cursor_pos)
                    .map(|ray| ray.origin.truncate())
                {
                    let scale_factor = w.scale_factor();
                    let physical_cursor_pos = cursor_pos * scale_factor;
                    if !node_query
                        .iter()
                        .filter(|&(_, _, &v)| v != Visibility::Hidden)
                        .any(|(&n, &t, _)| {
                            let pos = t.translation().truncate();
                            let half_size = n.size * 0.5;
                            let min = pos - half_size;
                            let max = pos + half_size;
                            // println!("min: {min:?}, max: {max:?}");
                            (min.x..max.x).contains(&physical_cursor_pos.x)
                                && (min.y..max.y).contains(&physical_cursor_pos.y)
                        })
                    {
                        new_mouse_pos = Some(hover_pos);

                        let hex = hex_space.pixel_to_ihex(hover_pos);
                        if hex_space.map.has_hex(&hex) {
                            new_hover_hex = Some(hex);
                        }
                    }
                }
            }
        }
    }

    if world_data.cur_hover_hex != new_hover_hex {
        world_data.prev_hover_hex = world_data.cur_hover_hex;
        world_data.cur_hover_hex = new_hover_hex;

        update_event.write(UpdateHighlightsEv);
    }
    if world_data.mouse_pos != new_mouse_pos {
        world_data.mouse_pos = new_mouse_pos;
    }
}

#[derive(Resource)]
pub struct WorldData {
    pub cur_hover_hex: Option<IVec3>,
    pub prev_hover_hex: Option<IVec3>,
    pub mouse_pos: Option<Vec2>,
}
impl Default for WorldData {
    fn default() -> Self {
        Self {
            cur_hover_hex: None,
            prev_hover_hex: None,
            mouse_pos: None,
        }
    }
}
