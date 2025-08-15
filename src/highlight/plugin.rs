use bevy::{
    app::{App, Plugin, PostUpdate, Startup},
    asset::Assets,
    ecs::{
        event::EventReader,
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    math::vec3,
    sprite::{Material2dPlugin, MeshMaterial2d},
};

use crate::{
    actions::resource::QueuedActions,
    consts::{HIGHLIGHT_COLORS, HIGHLIGHT_INTENSITIES, NUM_HIGHLIGHT_LAYERS},
    highlight::{
        asset::HighlightMat, component::PropagateHighlight, event::*, layers::Layer,
        resource::HighlightMap,
    },
    state_machine::turn_sm::resource::TurnData,
    world::{
        data::WorldData,
        hex_map::{
            hex::{component::HexMarker, env::r#type::EnvType, prop::r#type::PropType},
            hex_space::{HexEnts, HexSpace},
        },
        unit::group::Groups,
    },
};

pub struct HighlightPlugin;
impl Plugin for HighlightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<HighlightMat>::default())
            .add_event::<ClearLayerEv>()
            .add_event::<UpdateHoverEv>()
            .add_event::<UpdateTraversableEv>()
            .add_event::<UpdateAttackableEv>()
            .add_event::<UpdateAttackingEv>()
            .add_systems(Startup, setup_highlight_map)
            .add_systems(
                PostUpdate,
                (
                    clear_layer,
                    update_hover,
                    update_traversable,
                    update_attackable,
                    update_attacking,
                    update_materials,
                )
                    .chain(),
            );
    }
}

fn setup_highlight_map(mut commands: Commands, hex_space: Res<HexSpace>) {
    let mut highlight_map = HighlightMap::new(HIGHLIGHT_COLORS, HIGHLIGHT_INTENSITIES);

    for hex in hex_space.map.inner.keys() {
        highlight_map
            .map
            .add_hex(*hex, [false; NUM_HIGHLIGHT_LAYERS]);
    }
    commands.insert_resource(highlight_map);
}

fn clear_layer(mut ev: EventReader<ClearLayerEv>, mut highlight_map: ResMut<HighlightMap>) {
    for layer in ev.read() {
        highlight_map.clear_highlight(layer.inner);
    }
}

fn update_hover(
    mut update_event: EventReader<UpdateHoverEv>,
    mut highlight_map: ResMut<HighlightMap>,
    world_data: Res<WorldData>,
) {
    for _ in update_event.read() {
        highlight_map.clear_highlight(Layer::Hover);
        if let Some(cur_hover_hex) = world_data.hover_hex {
            highlight_map.set_highlight(Layer::Hover, true, cur_hover_hex);
        }
    }
}

fn update_traversable(
    mut update_traversable_ev: EventReader<UpdateTraversableEv>,
    mut highlight_map: ResMut<HighlightMap>,
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    turns: Res<QueuedActions>,
    hex_space: Res<HexSpace>,
) {
    for _ in update_traversable_ev.read() {
        highlight_map.clear_highlight(Layer::Traversable);
        if let Some(unit_id) = turn_data.unit {
            let u = groups.get_unit(unit_id);
            let mut source = u.pos;
            if let Some(queued_moves) = turns.movements.get(&unit_id) {
                if let Some(last_move) = queued_moves.last() {
                    source = last_move.to;
                }
            }
            let traversable_hexes = hex_space.map.flood_fill(
                source,
                u.get_move_range(),
                &vec![EnvType::Water],
                &vec![PropType::Wall],
            );

            if traversable_hexes.len() == 1 {
                return;
            }

            for (hex, _) in traversable_hexes {
                highlight_map.set_highlight(Layer::Traversable, true, hex);
            }
        }
    }
}

fn update_attackable(
    mut update_attackable_ev: EventReader<UpdateAttackableEv>,
    mut highlight_map: ResMut<HighlightMap>,
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    hex_space: Res<HexSpace>,
) {
    for _ in update_attackable_ev.read() {
        highlight_map.clear_highlight(Layer::Attackable);
        if let Some(unit_id) = turn_data.unit {
            if let Some(attack_index) = turn_data.attack {
                let u = groups.get_unit(unit_id);
                for hex in u.attacks[attack_index]
                    .rangefinder
                    .get_attackable(u.pos, &hex_space)
                {
                    highlight_map.set_highlight(Layer::Attackable, true, hex);
                }
            }
        }
    }
}

fn update_attacking(
    mut update_attacking_ev: EventReader<UpdateAttackingEv>,
    mut highlight_map: ResMut<HighlightMap>,
    turn_data: Res<TurnData>,
    world_data: Res<WorldData>,
    groups: Res<Groups>,
    hex_space: Res<HexSpace>,
) {
    for _ in update_attacking_ev.read() {
        highlight_map.clear_highlight(Layer::Attacking);
        if let Some(unit_id) = turn_data.unit {
            if let Some(attack_index) = turn_data.attack {
                if let Some(hover_pos) = world_data.hover_hex {
                    let u = groups.get_unit(unit_id);
                    for hex in u.attacks[attack_index]
                        .applicator
                        .get_effected_hexes(hover_pos, &hex_space)
                        .keys()
                        .into_iter()
                    {
                        highlight_map.set_highlight(Layer::Attacking, true, *hex);
                    }
                }
            }
        }
    }
}

fn update_materials(
    mut commands: Commands,
    hex_ents: Query<&HexEnts>,
    // hexes: Query<&mut MeshMaterial2d<HighlightMat>, With<HexMarker>>,
    // mut mats: ResMut<Assets<HighlightMat>>,
    mut highlight_map: ResMut<HighlightMap>,
) {
    if let Ok(hex_ents) = hex_ents.single() {
        while !highlight_map.needs_update.is_empty() {
            let hex = highlight_map.needs_update.pop().unwrap();
            let hex_ent = hex_ents.ents[&hex];

            let mut highlight_layer = None;
            if let Some(highlight_vec) = highlight_map.map.get_hex(&hex) {
                for i in 0..NUM_HIGHLIGHT_LAYERS {
                    if highlight_vec[i] {
                        highlight_layer = Some(i);
                        break;
                    }
                }
            }
            let propagate = if let Some(layer) = highlight_layer {
                let hsla = highlight_map.tints[layer];
                PropagateHighlight::new(
                    Some(vec3(hsla.hue, hsla.saturation, hsla.lightness)),
                    highlight_map.intensities[layer],
                )
            } else {
                PropagateHighlight::new(None, 0.0)
            };

            commands.entity(hex_ent).insert(propagate);
            // if let Ok(mat) = hexes.get(hex_ent) {
            //     if let Some(mat) = mats.get_mut(mat) {
            //         let mut highlight_layer = None;
            //         if let Some(highlight_vec) = highlight_map.map.get_hex(&hex) {
            //             for i in 0..NUM_HIGHLIGHT_LAYERS {
            //                 if highlight_vec[i] {
            //                     highlight_layer = Some(i);
            //                     break;
            //                 }
            //             }
            //         }

            //         if let Some(layer) = highlight_layer {
            //             let hsla = highlight_map.tints[layer];
            //             mat.tint_color = vec3(hsla.hue, hsla.saturation, hsla.lightness);
            //             mat.intensity = highlight_map.intensities[layer];
            //         } else {
            //             mat.intensity = 0.0;
            //         }
            //     }
            // }
        }
    }
}
