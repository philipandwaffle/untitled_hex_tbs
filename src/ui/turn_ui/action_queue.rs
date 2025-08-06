use bevy::{
    app::{Plugin, PostStartup},
    ecs::{
        bundle::Bundle,
        children,
        component::Component,
        entity::Entity,
        event::EventReader,
        prelude::SpawnRelated,
        query::With,
        system::{Commands, Query},
    },
    ui::{FlexDirection, Interaction, Overflow, Val, widget::Button},
};

use crate::{
    consts::SCROLL_LINE_HEIGHT,
    turn::events::QueueMovementEv,
    ui::{ContainerBundle, TextContainer},
};

pub struct ActionQueuePlugin;
impl Plugin for ActionQueuePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(PostStartup, setup_action_queue);
    }
}

fn setup_action_queue(mut commands: Commands, root: Query<Entity, With<QueuedActionsRoot>>) {
    if let Ok(r) = root.single() {
        if let Ok(mut c) = commands.get_entity(r) {
            c.with_child((
                ContainerBundle::default()
                    .with_height(50.0)
                    .with_flex_dir(FlexDirection::Column),
                children![
                    TextContainer::default().with_text("Selected unit's movements"),
                    DequeueMovementButtonBundle::default(),
                    (
                        (
                            QueuedMovementsRoot::default(),
                            ContainerBundle::default()
                                .with_flex_dir(FlexDirection::Column)
                                .with_overflow(Overflow::scroll_y())
                        ),
                        children![TextContainer::default().with_text("Dequeue last movement")]
                    )
                ],
            ));

            c.with_child((
                ContainerBundle::default().with_height(50.0),
                children![TextContainer::default().with_text("Selected unit's attacks"),],
            ));
        }
    }
}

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
// fn dequeue_movement(
//     interactions: Query<(&Interaction, &ActionButton), (Changed<Interaction>, With<Button>)>,
//     mut select_action_ev: EventWriter<SelectAttackEv>,
// ) {
//     for (interaction, action_button) in interactions.iter() {
//         match interaction {
//             Interaction::Pressed => {
//                 select_action_ev.write(SelectAttackEv(action_button.0));
//             }
//             Interaction::Hovered => {}
//             _ => {}
//         }
//     }
// }

#[derive(Component)]
pub struct QueuedActionsRoot;

#[derive(Component, Default)]
struct QueuedMovementsRoot {
    movements: Vec<Entity>,
}

#[derive(Component, Default)]
struct QueuedAttacksRoot {
    attacks: Vec<Entity>,
}

#[derive(Component, Default)]
struct QueuedMovement {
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
struct QueuedMovementBundle {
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
struct DequeueMovementButtonBundle {
    dequeue_movement: DequeueMovementButton,
    button: Button,
    container: ContainerBundle,
}
impl Default for DequeueMovementButtonBundle {
    fn default() -> Self {
        Self {
            dequeue_movement: DequeueMovementButton,
            button: Default::default(),
            container: ContainerBundle::default().with_height_px(SCROLL_LINE_HEIGHT),
        }
    }
}

#[derive(Component)]
struct DequeueMovementButton;
