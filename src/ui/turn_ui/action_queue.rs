use std::process::CommandArgs;

use bevy::{
    app::{First, Last, Plugin, PostStartup, PreUpdate, Update},
    ecs::{
        bundle::Bundle,
        children,
        component::Component,
        entity::Entity,
        event::{EventReader, EventWriter},
        hierarchy::Children,
        prelude::SpawnRelated,
        query::{Changed, With},
        system::{Commands, Query, Res},
    },
    ui::{FlexDirection, Interaction, Overflow, Val},
};

use crate::{
    actions::{
        actions::QueuedActions,
        events::{DequeueMovementEv, QueueMovementEv},
    },
    consts::{
        DEQUEUE_MOVEMENT_BUTTON_HOVER, DEQUEUE_MOVEMENT_BUTTON_NORMAL,
        DEQUEUE_MOVEMENT_BUTTON_PRESS, SCROLL_LINE_HEIGHT,
    },
    highlight::UpdateTraversableEv,
    state_machine::turn_sm::{SelectUnitEv, TurnData},
    ui::{ButtonColors, ButtonContainer, ContainerBundle, TextContainer},
};

pub struct ActionQueuePlugin;
impl Plugin for ActionQueuePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(PostStartup, setup_action_queue);
        app.add_systems(First, dequeue_movement_pressed);
        app.add_systems(PreUpdate, (queue_movement, dequeue_movement, change_unit));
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
                    (
                        DequeueMovementButtonBundle::default(),
                        children![TextContainer::default().with_text("Dequeue last movement")]
                    ),
                    (
                        QueuedMovementsRoot::default(),
                        ContainerBundle::default()
                            .with_flex_dir(FlexDirection::Column)
                            .with_overflow(Overflow::scroll_y())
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

fn change_unit(
    mut commands: Commands,
    mut select_unit_ev: EventReader<SelectUnitEv>,
    mut movement_root: Query<(Entity, &mut QueuedMovementsRoot)>,
    turns: Res<QueuedActions>,
) {
    for potential_unit_id in select_unit_ev.read() {
        if let Ok((root_ent, mut queued_movements_root)) = movement_root.single_mut() {
            commands.entity(root_ent).despawn_related::<Children>();
            queued_movements_root.inner.clear();

            if let Some(unit_id) = potential_unit_id.0 {
                if let Some(moves) = turns.movements.get(&unit_id) {
                    for m in moves.iter() {
                        let ent = commands
                            .spawn(
                                TextContainer::from_container(
                                    ContainerBundle::default().with_width(100.0),
                                )
                                .with_text(&format!("to {:?}", m.to)),
                            )
                            .id();
                        queued_movements_root.inner.push(ent);
                        commands.entity(root_ent).add_child(ent);
                    }
                }
            }
        }
    }
}

fn queue_movement(
    mut commands: Commands,
    mut movement_events: EventReader<QueueMovementEv>,
    mut movement_root: Query<(Entity, &mut QueuedMovementsRoot)>,
) {
    if let Ok((root_ent, mut movements)) = movement_root.single_mut() {
        for m in movement_events.read() {
            let ent = commands
                .spawn(
                    TextContainer::from_container(ContainerBundle::default().with_width(100.0))
                        .with_text(&format!("to {:?}", m.queued_move.to)),
                )
                .id();
            if let Ok(mut root_commands) = commands.get_entity(root_ent) {
                root_commands.add_child(ent);
                movements.inner.push(ent);
            } else {
                commands.entity(ent).despawn();
            }
        }
    }
}
fn dequeue_movement_pressed(
    turn_data: Res<TurnData>,
    turns: Res<QueuedActions>,
    interactions: Query<&Interaction, (Changed<Interaction>, With<DequeueMovementButton>)>,
    mut dequeue_movement_ev: EventWriter<DequeueMovementEv>,
    mut update_traversable_ev: EventWriter<UpdateTraversableEv>,
) {
    for interaction in interactions.iter() {
        match interaction {
            Interaction::Pressed => {
                if let Some(unit_id) = turn_data.unit {
                    if turns
                        .movements
                        .get(&unit_id)
                        .is_none_or(|moves| moves.len() == 0)
                    {
                        return;
                    }

                    dequeue_movement_ev.write(DequeueMovementEv::new(unit_id));
                    update_traversable_ev.write(UpdateTraversableEv);
                }
            }
            _ => {}
        }
    }
}
fn dequeue_movement(
    mut commands: Commands,
    mut queued_movement_root: Query<&mut QueuedMovementsRoot>,
    mut dequeue_movement_ev: EventReader<DequeueMovementEv>,
) {
    if dequeue_movement_ev.is_empty() {
        return;
    }
    if let Ok(mut root) = queued_movement_root.single_mut() {
        for _ in dequeue_movement_ev.read() {
            if let Some(ent) = root.inner.pop() {
                commands.entity(ent).despawn();
            }
        }
    }
}

#[derive(Component)]
pub struct QueuedActionsRoot;

#[derive(Component, Default)]
struct QueuedMovementsRoot {
    inner: Vec<Entity>,
}

#[derive(Component, Default)]
struct QueuedAttacksRoot {
    attacks: Vec<Entity>,
}

// #[derive(Component, Default)]
// struct QueuedMovement {
//     unit_id: [usize; 2],
//     move_index: usize,
// }
// impl QueuedMovement {
//     pub fn new(unit_id: [usize; 2], move_index: usize) -> Self {
//         return Self {
//             unit_id,
//             move_index,
//         };
//     }
// }

// #[derive(Bundle)]
// struct QueuedMovementBundle {
//     queued_movement: QueuedMovement,
//     container: ContainerBundle,
// }
// impl QueuedMovementBundle {
//     pub fn new(unit_id: [usize; 2], move_index: usize) -> Self {
//         let mut container = ContainerBundle::default();
//         container.node.min_height = Val::Px(SCROLL_LINE_HEIGHT);
//         container.node.max_height = Val::Px(SCROLL_LINE_HEIGHT);

//         return Self {
//             queued_movement: QueuedMovement::new(unit_id, move_index),
//             container,
//         };
//     }
// }

#[derive(Bundle)]
struct DequeueMovementButtonBundle {
    dequeue_movement: DequeueMovementButton,
    container: ButtonContainer,
}
impl Default for DequeueMovementButtonBundle {
    fn default() -> Self {
        Self {
            dequeue_movement: DequeueMovementButton,
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_height_px(SCROLL_LINE_HEIGHT)
                    .with_width(100.0),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(DEQUEUE_MOVEMENT_BUTTON_NORMAL)
                    .with_hover(DEQUEUE_MOVEMENT_BUTTON_HOVER)
                    .with_press(DEQUEUE_MOVEMENT_BUTTON_PRESS),
            ),
        }
    }
}

#[derive(Component)]
struct DequeueMovementButton;
