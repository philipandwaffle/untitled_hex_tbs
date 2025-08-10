use std::ops::{Index, IndexMut};

use bevy::{
    asset::Handle,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderRef},
    sprite::{Material2d, Material2dPlugin},
};

use crate::{
    actions::resource::QueuedActions,
    state_machine::turn_sm::resource::TurnData,
    world::{
        data::WorldData,
        hex_map::{
            hex::{EnvType, HexMarker, PropType},
            hex_map::HexMap,
            hex_space::{HexEnts, HexSpace},
        },
        unit::group::Groups,
    },
};

pub const SHADER_ASSET_PATH: &str = "shaders/highlight.wgsl";
pub const NUM_HIGHLIGHT_LAYERS: usize = 4;

#[derive(Clone, Copy)]
enum Layer {
    Debug,
    Hover,
    Attacking,
    Traversable,
}

impl<T> Index<Layer> for [T] {
    type Output = T;
    fn index(&self, index: Layer) -> &Self::Output {
        match index {
            Layer::Debug => &self[0],
            Layer::Hover => &self[1],
            Layer::Attacking => &self[2],
            Layer::Traversable => &self[3],
        }
    }
}
impl<T> IndexMut<Layer> for [T] {
    fn index_mut(&mut self, index: Layer) -> &mut Self::Output {
        match index {
            Layer::Debug => &mut self[0],
            Layer::Hover => &mut self[1],
            Layer::Attacking => &mut self[2],
            Layer::Traversable => &mut self[3],
        }
    }
}

#[derive(Event, Debug)]
pub struct UpdateHoverEv;

#[derive(Event, Debug)]
pub struct UpdateTraversableEv;

#[derive(Event, Debug)]
pub struct ClearTraversableEv;

#[derive(Event, Debug)]
pub struct UpdateAttackingEv;

pub struct HighlightPlugin;
impl Plugin for HighlightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<HighlightMat>::default())
            .add_event::<UpdateHoverEv>()
            .add_event::<UpdateTraversableEv>()
            .add_event::<ClearTraversableEv>()
            .add_event::<UpdateAttackingEv>()
            .add_systems(Startup, setup_highlight_map)
            .add_systems(
                PostUpdate,
                (
                    update_hover,
                    update_attacking,
                    update_traversable,
                    clear_traversable,
                    update_materials,
                )
                    .chain(),
            );
    }
}

fn setup_highlight_map(mut commands: Commands, hex_space: Res<HexSpace>) {
    let mut highlight_map = HighlightMap::new(
        [
            Hsla::hsl(0.0, 1.0, 1.0),
            Hsla::hsl(0.0, 1.0, 1.0),
            Hsla::hsl(0.0, 1.0, 1.0),
            Hsla::hsl(135.0, 1.0, 1.0),
        ],
        [1.0, 1.0, 0.2, 0.2],
    );

    for hex in hex_space.map.inner.keys() {
        highlight_map
            .map
            .add_hex(*hex, [false; NUM_HIGHLIGHT_LAYERS]);
    }
    commands.insert_resource(highlight_map);
}

fn update_hover(
    mut update_event: EventReader<UpdateHoverEv>,
    mut highlight_map: ResMut<HighlightMap>,
    world_data: Res<WorldData>,
) {
    for _ in update_event.read() {
        highlight_map.clear_highlight(Layer::Hover);
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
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

fn clear_traversable(
    mut ev: EventReader<ClearTraversableEv>,
    mut highlight_map: ResMut<HighlightMap>,
) {
    for _ in ev.read() {
        highlight_map.clear_highlight(Layer::Traversable);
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
                if let Some(hover_pos) = world_data.cur_hover_hex {
                    let u = groups.get_unit(unit_id);
                    for hex in u.attacks[attack_index]
                        .get_effected_hexes(hover_pos, &hex_space)
                        .keys()
                        .into_iter()
                    {
                        highlight_map.set_highlight(Layer::Traversable, true, *hex);
                    }
                }
            }
        }
    }
}

fn update_materials(
    hex_ents: Query<&HexEnts>,
    hexes: Query<&mut MeshMaterial2d<HighlightMat>, With<HexMarker>>,
    mut mats: ResMut<Assets<HighlightMat>>,
    mut highlight_map: ResMut<HighlightMap>,
) {
    if let Ok(hexc_ents) = hex_ents.single() {
        while !highlight_map.needs_update.is_empty() {
            let hex: IVec3 = highlight_map.needs_update.pop().unwrap();

            if let Ok(mat) = hexes.get(hexc_ents.ents[&hex]) {
                if let Some(mat) = mats.get_mut(mat) {
                    let mut highlight_layer = None;
                    if let Some(highlight_vec) = highlight_map.map.get_hex(&hex) {
                        for i in 0..NUM_HIGHLIGHT_LAYERS {
                            if highlight_vec[i] {
                                highlight_layer = Some(i);
                                continue;
                            }
                        }
                    }

                    if let Some(layer) = highlight_layer {
                        let hsla = highlight_map.tints[layer];
                        mat.tint_color = vec3(hsla.alpha, hsla.saturation, hsla.lightness);
                        mat.intensity = highlight_map.intensities[layer];
                    } else {
                        mat.intensity = 0.0;
                    }
                }
            }
        }
    }
}

#[derive(Resource)]
pub struct HighlightMap<const LAYERS: usize = NUM_HIGHLIGHT_LAYERS> {
    map: HexMap<[bool; LAYERS]>,
    tints: [Hsla; LAYERS],
    intensities: [f32; LAYERS],
    needs_update: Vec<IVec3>,
}
impl<const LAYERS: usize> HighlightMap<LAYERS> {
    pub fn new(tints: [Hsla; LAYERS], intensities: [f32; LAYERS]) -> Self {
        return Self {
            map: HexMap::new(),
            tints,
            intensities,
            needs_update: vec![],
        };
    }

    pub fn get(&self, pos: &IVec3) -> Option<&[bool; LAYERS]> {
        return self.map.inner.get(pos);
    }

    pub fn get_mut(&mut self, pos: &IVec3) -> Option<&mut [bool; LAYERS]> {
        return self.map.inner.get_mut(pos);
    }

    fn set_highlight(&mut self, layer: Layer, value: bool, pos: IVec3) {
        if let Some(highlight) = self.get_mut(&pos) {
            highlight[layer] = value;
            self.needs_update.push(pos);
        }
    }
    fn clear_highlight(&mut self, layer: Layer) {
        for (hex, layers) in self.map.inner.iter_mut() {
            if layers[layer] {
                layers[layer] = false;
                self.needs_update.push(*hex);
            }
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HighlightMat {
    #[uniform(0)]
    pub color: Vec3,
    #[uniform(1)]
    pub tint_color: Vec3,
    #[uniform(2)]
    pub intensity: f32,
}
impl HighlightMat {
    pub fn new(color: Vec3, tint_color: Vec3) -> Self {
        return Self {
            color,
            tint_color,
            intensity: 0.0,
        };
    }
}

impl Material2d for HighlightMat {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
