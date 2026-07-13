use bevy::{
    asset::Assets,
    camera::visibility::Visibility,
    color::{Color, ColorToComponents},
    ecs::bundle::Bundle,
    math::Vec2,
    render::mesh::Mesh2d,
    sprite_render::MeshMaterial2d,
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MeshKey},
    consts::{STAT_BAR_SCALE, STAT_Z},
    world::unit::hud::{asset::StatBarMat, component::StatBar},
};

#[derive(Bundle)]
pub struct StatBundle {
    trans: Transform,
    stat_bar: StatBar,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<StatBarMat>,
}
impl StatBundle {
    pub fn new(
        handles: &Handles,
        mats: &mut Assets<StatBarMat>,
        offset: Vec2,
        foreground_color: Color,
        background_color: Color,
    ) -> Self {
        return Self {
            trans: Transform::from_translation(offset.extend(STAT_Z)).with_scale(STAT_BAR_SCALE),
            stat_bar: StatBar,
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Rectangle)),
            mat: MeshMaterial2d(mats.add(StatBarMat::new(
                foreground_color.to_linear().to_vec4(),
                background_color.to_linear().to_vec4(),
                0.0,
            ))),
        };
    }
}
