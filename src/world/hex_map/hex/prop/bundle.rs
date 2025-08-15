use std::f32::consts::PI;

use bevy::{
    color::Color,
    ecs::{bundle::Bundle, entity::Entity, system::Commands},
    math::{Quat, Vec3, vec3},
    render::{mesh::Mesh2d, storage, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::PROP_Z,
    spawnable::Spawnable,
    world::hex_map::hex::prop::{
        WALL_POST_SCALE, WALL_SEG_SCALE,
        component::{PropRoot, WallRoot},
    },
};

#[derive(Bundle, Default)]
pub struct PropRootBundle {
    marker: PropRoot,
    transform: Transform,
    vis: Visibility,
}
impl Spawnable<()> for PropRootBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity
    where
        Self: Sized,
    {
        return commands.spawn(self).id();
    }
}

#[derive(Bundle)]
pub struct WallSegBundle {
    transform: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl WallSegBundle {
    pub fn from_wall_seg(handles: &Handles, wall_type_index: Option<usize>) -> Self {
        let mesh = match wall_type_index {
            None => handles.get_mesh(MeshKey::Circle),
            Some(_) => handles.get_mesh(MeshKey::Rectangle),
        };

        let trans = match wall_type_index {
            None => Transform::default().with_scale(WALL_POST_SCALE),
            Some(i) => {
                let quat = Quat::from_rotation_z(2.0 * PI * ((4 + i) as f32 / 6.0));
                Transform::default()
                    .with_translation(quat.mul_vec3(vec3(0.0, 0.5, PROP_Z)))
                    .with_rotation(quat)
                    .with_scale(WALL_SEG_SCALE)
            }
        };

        return Self {
            transform: trans,
            vis: Visibility::Inherited,
            mesh: Mesh2d(mesh),
            mat: MeshMaterial2d(handles.get_mat(MatKey::LightGrey)),
        };
    }
}
impl Spawnable<()> for WallSegBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity
    where
        Self: Sized,
    {
        return commands.spawn(self).id();
    }
}

#[derive(Bundle, Default)]
pub struct WallBundle {
    marker: WallRoot,
    transform: Transform,
    vis: Visibility,
}
impl Spawnable<&Handles> for WallBundle {
    fn spawn(self, commands: &mut Commands, handles: &Handles) -> Entity
    where
        Self: Sized,
    {
        let me = commands.spawn(self).id();

        let post_ent = WallSegBundle::from_wall_seg(handles, None).spawn(commands, ());
        commands.entity(me).add_child(post_ent);
        return me;
    }
}
