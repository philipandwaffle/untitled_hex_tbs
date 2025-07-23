use std::ops::{Index, IndexMut};

use bevy::{
    asset::Handle,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderRef},
    sprite::{Material2d, Material2dPlugin},
};

use crate::world::{
    data::WorldData,
    hex_map::{
        hex::{EnvType, Hex, HexMarker},
        hex_map::HexMap,
        hex_space::{HexEnts, HexSpace},
    },
};

pub const SHADER_ASSET_PATH: &str = "shaders/highlight.wgsl";
pub const NUM_HIGHLIGHT_LAYERS: usize = 3;

enum Layer {
    Debug,
    Hover,
    Attack,
}

impl<T> Index<Layer> for [T] {
    type Output = T;
    fn index(&self, index: Layer) -> &Self::Output {
        match index {
            Layer::Debug => &self[0],
            Layer::Hover => &self[1],
            Layer::Attack => &self[2],
        }
    }
}
impl<T> IndexMut<Layer> for [T] {
    fn index_mut(&mut self, index: Layer) -> &mut Self::Output {
        match index {
            Layer::Debug => &mut self[0],
            Layer::Hover => &mut self[1],
            Layer::Attack => &mut self[2],
        }
    }
}

#[derive(Event)]
pub struct UpdateHighlightsEv;

// #[derive(Event)]
// pub struct UpdateHoverEv;

pub struct HighlightPlugin;
impl Plugin for HighlightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<HighlightMat>::default())
            .add_systems(Startup, setup_highlight_map)
            .add_systems(Update, (update_highlight_map, update_materials))
            .add_event::<UpdateHighlightsEv>();
    }
}

fn setup_highlight_map(mut commands: Commands, hex_space: Res<HexSpace>) {
    let mut highlight_map = HighlightMap::new(
        [
            Hsla::hsl(0.0, 1.0, 1.0),
            Hsla::hsl(0.0, 1.0, 1.0),
            Hsla::hsl(0.0, 1.0, 1.0),
        ],
        [1.0, 0.2, 0.2],
    );

    for hex in hex_space.map.data.keys() {
        highlight_map
            .map
            .add_hex(*hex, [false; NUM_HIGHLIGHT_LAYERS]);
    }
    commands.insert_resource(highlight_map);
}

fn update_highlight_map(
    mut update_event: EventReader<UpdateHighlightsEv>,
    mut highlight_map: ResMut<HighlightMap>,
    world_data: Res<WorldData>,
    hex_space: Res<HexSpace>,
) {
    if update_event.is_empty() {
        return;
    }

    update_event.clear();

    if let Some(prev_hover_hex) = world_data.prev_hover_hex {
        highlight_map.set_highlight(Layer::Hover, false, prev_hover_hex);

        // for hex in HexMap::<Hex>::line(IVec3::ZERO, prev_hover_hex, 0.2) {
        //     highlight_map.set_highlight(Layer::Debug, false, hex);
        // }
        for hex in hex_space
            .map
            .los_fill(prev_hover_hex, 3, 0.2, &vec![EnvType::Water], &vec![])
        {
            highlight_map.set_highlight(Layer::Debug, false, hex);
        }
    }
    if let Some(cur_hover_hex) = world_data.cur_hover_hex {
        highlight_map.set_highlight(Layer::Hover, true, cur_hover_hex);

        // for hex in HexMap::<Hex>::line(IVec3::ZERO, cur_hover_hex, 0.2) {
        //     highlight_map.set_highlight(Layer::Debug, true, hex);
        // }
        for hex in hex_space
            .map
            .los_fill(cur_hover_hex, 3, 0.2, &vec![EnvType::Water], &vec![])
        {
            highlight_map.set_highlight(Layer::Debug, true, hex);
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
        return self.map.data.get(pos);
    }

    pub fn get_mut(&mut self, pos: &IVec3) -> Option<&mut [bool; LAYERS]> {
        return self.map.data.get_mut(pos);
    }

    fn set_highlight(&mut self, layer: Layer, value: bool, pos: IVec3) {
        if let Some(highlight) = self.get_mut(&pos) {
            highlight[layer] = value;
            self.needs_update.push(pos);
        }
    }
}

#[derive(Resource)]
pub struct HighlightMatHandle(Handle<HighlightMat>);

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
