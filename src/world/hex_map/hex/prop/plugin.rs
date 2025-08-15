use bevy::{
    app::{App, Plugin, PostStartup},
    ecs::{
        entity::Entity,
        hierarchy::ChildOf,
        query::With,
        system::{Commands, Query, Res},
    },
};

use crate::{
    assets::handles::Handles,
    spawnable::Spawnable,
    world::hex_map::{
        hex::{
            component::HexMarker,
            prop::{
                bundle::WallSegBundle,
                component::{PropRoot, WallRoot},
                r#type::PropType,
            },
        },
        hex_map::NEIGHBOURS,
        hex_space::HexSpace,
    },
};

pub struct PropPlugin;
impl Plugin for PropPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, setup_walls_segments);
    }
}

fn setup_walls_segments(
    mut commands: Commands,
    hexes: Query<&HexMarker>,
    prop_roots: Query<&ChildOf, With<PropRoot>>,
    wall_roots: Query<(Entity, &ChildOf), With<WallRoot>>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
) {
    for (wall_root, prop_root_ent) in wall_roots.iter() {
        if let Ok(hex_ent) = prop_roots.get(prop_root_ent.0) {
            if let Ok(hex_marker) = hexes.get(hex_ent.0) {
                let hex_pos = hex_marker.inner;

                for i in 0..NEIGHBOURS.len() {
                    if let Some(hex) = hex_space.map.get_hex(&(hex_pos + NEIGHBOURS[i])) {
                        if hex.props.contains(&PropType::Wall) {
                            let wall_seg = WallSegBundle::from_wall_seg(&handles, Some(i))
                                .spawn(&mut commands, ());
                            commands.entity(wall_root).add_child(wall_seg);
                        }
                    }
                }
            }
        }
    }
}
