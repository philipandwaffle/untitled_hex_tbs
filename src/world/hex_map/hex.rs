use std::f32::consts::PI;

use bevy::{
    asset::Assets,
    color::{Hue, Luminance, Saturation},
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{IVec3, Quat, Vec2, Vec3, ivec3, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    highlight::{HighlightMat, HighlightMatHandle},
    spawnable::Spawnable,
    world::{
        consts::{HEX_SCALE, HEX_Z},
        effect::Effect,
    },
};

#[derive(Component)]
pub struct HexMarker(IVec3);

#[derive(Bundle)]
pub struct HexBundle {
    marker: HexMarker,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<HighlightMat>,
}
impl HexBundle {
    pub fn new(
        handles: &Handles,
        mats: &mut Assets<HighlightMat>,
        hex: &Hex,
        hex_pos: IVec3,
        pixel_pos: Vec2,
    ) -> Self {
        let color = match hex.env_type {
            EnvType::None => handles.colors[&MatKey::Black],
            EnvType::Grass => handles.colors[&MatKey::Green],
            EnvType::Water => handles.colors[&MatKey::SkyBlue],
        };
        let color = vec3(color.hue(), color.saturation(), color.luminance());

        return Self {
            marker: HexMarker(hex_pos),
            trans: Transform::from_translation(pixel_pos.extend(HEX_Z))
                .with_rotation(Quat::from_rotation_z(PI / 6.0))
                .with_scale(vec3(HEX_SCALE, HEX_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Hex)),
            mat: MeshMaterial2d(mats.add(HighlightMat::new(color, vec3(0.5, 0.5, 0.5)))),
        };
    }
}
impl Spawnable<()> for HexBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity {
        return commands.spawn(self).id();
    }
}

#[derive(Default)]
pub struct Hex {
    pub props: Vec<PropType>,
    pub env_type: EnvType,
    pub effects: Vec<Box<dyn Effect + Sync + Send>>,
}
impl Hex {
    pub fn from_env(env_type: EnvType) -> Self {
        return Self {
            env_type,
            props: vec![],
            effects: vec![],
        };
    }

    pub fn apply_effects(&mut self, mut effects: Vec<Box<dyn Effect + Sync + Send>>) {
        self.effects.append(&mut effects);
    }

    pub fn matches_filter(
        &self,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> bool {
        return env_type_filter.contains(&self.env_type)
            || prop_filter.iter().any(|p| self.props.contains(p));
    }
}
impl Traversable for Hex {
    fn traversable(&self) -> bool {
        return self.env_type.traversable() && self.props.iter().all(|p| p.traversable());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropType {
    Wall,
    Fire,
}
impl Traversable for PropType {
    fn traversable(&self) -> bool {
        match self {
            PropType::Wall => false,
            PropType::Fire => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnvType {
    None,
    Grass,
    Water,
}
impl Default for EnvType {
    fn default() -> Self {
        return Self::None;
    }
}
impl Traversable for EnvType {
    fn traversable(&self) -> bool {
        match self {
            EnvType::None => false,
            EnvType::Grass => true,
            EnvType::Water => false,
        }
    }
}

pub trait Traversable {
    fn traversable(&self) -> bool;
}

pub trait ICubeHex {
    fn hex_distance(&self, rhs: Self) -> u32;
}
impl ICubeHex for IVec3 {
    fn hex_distance(&self, rhs: Self) -> u32 {
        let dir = rhs - self;
        return (dir.x.abs() + dir.y.abs() + dir.z.abs()) as u32 / 2;
    }
}

pub trait CubeHex {
    fn hex_distance(&self, rhs: Self) -> f32;
    fn hex_round(&self) -> IVec3;
}
impl CubeHex for Vec3 {
    fn hex_distance(&self, rhs: Self) -> f32 {
        let dir = rhs - self;
        return (dir.x.abs() + dir.y.abs() + dir.z.abs()) / 2.0;
    }
    fn hex_round(&self) -> IVec3 {
        let mut x_round = self.x.round();
        let mut y_round = self.y.round();
        let mut z_round = self.z.round();

        let x_diff = (x_round - self.x).abs();
        let y_diff = (y_round - self.y).abs();
        let z_diff = (z_round - self.z).abs();

        if x_diff > y_diff && x_diff > z_diff {
            x_round = -y_round - z_round;
        } else if y_diff > z_diff {
            y_round = -x_round - z_round;
        } else {
            z_round = -x_round - y_round;
        }

        return ivec3(x_round as i32, y_round as i32, z_round as i32);
    }
}
