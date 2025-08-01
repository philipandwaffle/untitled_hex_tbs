use bevy::{
    app::Plugin,
    ecs::{
        bundle::Bundle,
        component::Component,
        entity::Entity,
        event::EventReader,
        query::With,
        system::{Commands, Query},
    },
    ui::{Val, widget::Button},
};

use crate::{consts::SCROLL_LINE_HEIGHT, turn::events::QueueMovementEv, ui::ContainerBundle};

pub struct ActionQueuePlugin;
impl Plugin for ActionQueuePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        todo!()
    }
}

fn setup_movement(){}

fn queue_movement(
    mut commands: Commands,
    mut movement_events: EventReader<QueueMovementEv>,
    movement_root: Query<Entity, With<QueuedMovementsRoot>>,
) {
    if let Ok(root_ent) = movement_root.single() {
        for m in movement_events.read() {
            if let Ok(root_commands) = commands.get_entity(root_ent) {
                // root_commands.add_child(child);
            }
        }
    }
}

#[derive(Component)]
pub struct QueuedMovementsRoot;

#[derive(Component, Default)]
pub struct QueuedMovement {
    unit_id: [usize; 2],
    move_index: usize,
}
impl QueuedMovement {
    pub fn new(unit_id: [usize; 2], move_index: usize) -> Self {
        return Self {
            unit_id,
            move_index,
        };
    }
}

#[derive(Bundle)]
pub struct QueuedMovementBundle {
    queued_movement: QueuedMovement,
    container: ContainerBundle,
}
impl QueuedMovementBundle {
    pub fn new(unit_id: [usize; 2], move_index: usize) -> Self {
        let mut container = ContainerBundle::default();
        container.node.min_height = Val::Px(SCROLL_LINE_HEIGHT);
        container.node.max_height = Val::Px(SCROLL_LINE_HEIGHT);

        return Self {
            queued_movement: QueuedMovement::new(unit_id, move_index),
            container,
        };
    }
}

#[derive(Bundle)]
pub struct DequeueMovementButtonBundle {
    dequeue_movement: DequeueMovementButton,
    button: Button,
    container: ContainerBundle,
}

#[derive(Component)]
pub struct DequeueMovementButton;
