use bevy::{
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::vec3,
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    spawnable::Spawnable,
    world::{
        consts::{UNIT_SCALE, UNIT_Z},
        hex_map::hex_space::HexSpace,
        unit::unit::Unit,
    },
};

#[derive(Component)]
pub struct UnitMarker([usize; 2]);

#[derive(Bundle)]
pub struct UnitBundle {
    unit_marker: UnitMarker,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl UnitBundle {
    pub fn new(unit: &Unit, unit_id: [usize; 2], hex_space: &HexSpace, handles: &Handles) -> Self {
        return Self {
            unit_marker: UnitMarker(unit_id),
            trans: Transform::from_translation(
                hex_space.ihex_to_pixel(unit.pos_hex).extend(UNIT_Z),
            )
            .with_scale(vec3(UNIT_SCALE, UNIT_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Circle)),
            mat: MeshMaterial2d(handles.get_mat(MatKey::Purple)),
        };
    }
}
impl Spawnable<()> for UnitBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity
    where
        Self: Sized,
    {
        return commands.spawn(self).id();
    }
}

pub struct HealthBarBundle {
    marker: HealthBarMarker,
}
#[derive(Component)]
pub struct HealthBarMarker {
    cur: f32,
    max: f32,
}
