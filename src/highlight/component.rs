use bevy::ecs::{
    component::{Component, HookContext},
    hierarchy::Children,
    world::DeferredWorld,
};

#[derive(Component)]
#[component(on_add = propagate_custom_data)]
pub struct PropagateHighlight;

fn propagate_custom_data(world: DeferredWorld, ctx: HookContext) {
    if let Some(mut query) = world.try_query::<&Children>() {
        for children in query.iter(&world) {}
    }
    // ctx.
}
