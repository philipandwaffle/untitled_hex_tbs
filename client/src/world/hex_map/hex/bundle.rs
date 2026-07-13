use bevy::{
    asset::Assets,
    camera::visibility::Visibility,
    ecs::{bundle::Bundle, entity::Entity, system::Commands},
    math::{IVec3, Vec2},
    transform::components::Transform,
};
use common::world::hex_map::hex::{hex::Hex, prop::r#type::PropType};

use crate::{
    assets::handles::Handles,
    consts::HEX_Z,
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::hex::{
        component::HexMarker,
        env::bundle::EnvBundle,
        prop::bundle::{PropRootBundle, WallBundle},
    },
};

#[derive(Bundle)]
pub struct HexBundle {
    marker: HexMarker,
    trans: Transform,
    vis: Visibility,
}
impl HexBundle {
    pub fn new(hex_pos: IVec3, pixel_pos: Vec2) -> Self {
        return Self {
            marker: HexMarker::new(hex_pos),
            trans: Transform::from_translation(pixel_pos.extend(HEX_Z)),
            vis: Visibility::Inherited,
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
                    PropType::Wall => {
                        prop_children.push(WallBundle::default().spawn(commands, handles));
                    }
                    PropType::Fire => todo!(),
                }
            }
            commands.entity(prop_root_ent).add_children(&prop_children);
        }

        commands.entity(me).add_children(&hex_children);
        return me;
    }
}
