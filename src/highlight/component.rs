use bevy::{
    asset::{Assets, DirectAssetAccessExt},
    ecs::{
        component::{Component, HookContext},
        entity::Entity,
        hierarchy::Children,
        query::QueryState,
        system::{Commands, Query, ResMut},
        world::DeferredWorld,
    },
    math::Vec3,
    sprite::MeshMaterial2d,
};

use crate::{
    highlight::asset::HighlightMat,
    world::hex_map::hex::prop::{self, component::PropRoot},
};

#[derive(Component, Clone, Copy)]
#[component(on_add = propagate_custom_data)]
pub struct PropagateHighlight {
    tint_color: Option<Vec3>,
    intensity: f32,
}
impl PropagateHighlight {
    pub fn new(tint_color: Option<Vec3>, intensity: f32) -> Self {
        return Self {
            tint_color,
            intensity,
        };
    }
}

fn propagate_custom_data(mut world: DeferredWorld, ctx: HookContext) {
    let me = ctx.entity;
    let propagate = *world
        .try_query::<&PropagateHighlight>()
        .unwrap()
        .get(&world, me)
        .unwrap();

    // let mut commands = world.commands();
    let mut propagate_ents = vec![];

    if let Some(mut children_q) = world.try_query::<&Children>() {
        if let Some(mut highlight_mat) = world.try_query::<&mut MeshMaterial2d<HighlightMat>>() {
            if let Ok(mesh_mat) = highlight_mat.get(&world, me) {
                let handle = mesh_mat.0.clone();
                if let Some(mut mat_asset) = world.get_resource_mut::<Assets<HighlightMat>>() {
                    if let Some(mat) = mat_asset.get_mut(&handle) {
                        if let Some(tint_color) = propagate.tint_color {
                            mat.tint_color = tint_color;
                        }
                        mat.intensity = propagate.intensity;
                    }
                }
            }

            if let Ok(children) = children_q.get(&world, me) {
                for c in children.iter() {
                    propagate_ents.push(*c);
                }
            }
        }
    }

    for propagators in propagate_ents {
        world.commands().entity(propagators).insert(propagate);
    }
    world.commands().entity(me).remove::<PropagateHighlight>();
}
