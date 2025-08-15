use std::f32::consts::PI;

use bevy::{
    asset::Assets,
    color::{Hue, Luminance, Saturation},
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{IVec3, Quat, Vec2, Vec3, ivec3, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::MeshMaterial2d,
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{HEX_SCALE, HEX_Z},
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::{
        effect::Effect,
        hex_map::{
            hex::{
                component::HexMarker,
                env::{bundle::EnvBundle, r#type::EnvType},
                hex::Hex,
                prop::bundle::{PropRootBundle, WallBundle, WallSegBundle},
            },
            hex_space::{self, HexSpace},
        },
    },
};

#[derive(Bundle)]
pub struct HexBundle {
    marker: HexMarker,
    trans: Transform,
    vis: Visibility,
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
            marker: HexMarker::new(hex_pos),
            trans: Transform::from_translation(pixel_pos.extend(HEX_Z)),
            vis: Visibility::Inherited,
            mat: MeshMaterial2d(mats.add(HighlightMat::new(color, vec3(0.5, 0.5, 0.5)))),
        };
    }
}
impl Spawnable<(&Handles, &mut Assets<HighlightMat>, &Hex)> for HexBundle {
    fn spawn(
        self,
        commands: &mut Commands,
        args: (&Handles, &mut Assets<HighlightMat>, &Hex),
    ) -> Entity {
        let (handles, mats, hex) = args;
        let me = commands.spawn(self).id();

        let mut hex_children = vec![];
        let env_ent = EnvBundle::new(handles, mats, &hex.env_type).spawn(commands, ());
        hex_children.push(env_ent);

        let prop_root_ent = PropRootBundle::default().spawn(commands, ());
        hex_children.push(prop_root_ent);

        if !hex.props.is_empty() {
            let mut prop_children = vec![];
            for prop in hex.props.iter() {
                match prop {
                    super::prop::r#type::PropType::Wall => {
                        prop_children.push(WallBundle::default().spawn(commands, handles));
                    }
                    super::prop::r#type::PropType::Fire => todo!(),
                }
            }
            commands.entity(prop_root_ent).add_children(&prop_children);
        }

        commands.entity(me).add_children(&hex_children);
        return me;
    }
}
