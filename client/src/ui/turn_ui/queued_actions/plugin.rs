use bevy::{
    app::{First, Plugin, PostStartup, PreUpdate},
    ecs::{
        children,
        entity::Entity,
        event::{EventReader, EventWriter},
        hierarchy::Children,
        query::{Changed, With},
        relationship::OrderedRelationshipSourceCollection,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    state::state::OnEnter,
    ui::{FlexDirection, Interaction, Overflow},
};
use common::ui::bundle::{ContainerBundle, TextContainer};

use crate::{
    actions::{
        events::{DequeueAttackEv, DequeueMovementEv, QueueAttackEv, QueueMovementEv},
        resource::QueuedActions,
    },
    highlight::event::UpdateTraversableEv,
    state_machine::{
        game_sm::state::GameState,
        turn_sm::{event::SelectUnitEv, resource::TurnData},
    },
    ui::turn_ui::{
        plugin::TurnUIPlugin,
        queued_actions::{
            bundle::{DequeueAttackButtonBundle, DequeueMovementButtonBundle},
            component::{
                DequeueAttackButton, DequeueMovementButton, QueuedActionsRoot, QueuedAttacksRoot,
                QueuedMovementsRoot,
            },
        },
    },
};

pub struct ActionQueuePlugin;
impl Plugin for ActionQueuePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        );
        app.add_systems(
            First,
            (Self::dequeue_movement_pressed, Self::dequeue_attack_pressed),
        );
        app.add_systems(
            PreUpdate,
            (
                Self::queue_movement,
                Self::dequeue_movement,
                Self::queue_attack,
                Self::dequeue_attack,
                Self::change_unit,
            ),
        );
    }
}
impl ActionQueuePlugin {
    fn spawn_ui(mut commands: Commands, root: Query<Entity, With<QueuedActionsRoot>>) {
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
                    ContainerBundle::default()
                        .with_height(50.0)
                        .with_flex_dir(FlexDirection::Column),
                    children![
                        TextContainer::default().with_text("Selected unit's attacks"),
                        (
                            QueuedAttacksRoot::default(),
                            ContainerBundle::default()
                                .with_flex_dir(FlexDirection::Column)
                                .with_overflow(Overflow::scroll_y())
                        )
                    ],
                ));
            }
        }
    }

    fn change_unit(
        mut commands: Commands,
        mut select_unit_ev: EventReader<SelectUnitEv>,
        mut movement_root: Query<(Entity, &mut QueuedMovementsRoot)>,
        queued_actions: Res<QueuedActions>,
    ) {
        for ev in select_unit_ev.read() {
            if let Ok((root_ent, mut queued_movements_root)) = movement_root.single_mut() {
                commands.entity(root_ent).despawn_related::<Children>();
                queued_movements_root.inner.clear();

                if let Some(unit_id) = ev.unit {
                    if let Some(moves) = queued_actions.movements.get(&unit_id) {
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
        queued_actions: Res<QueuedActions>,
        interactions: Query<&Interaction, (Changed<Interaction>, With<DequeueMovementButton>)>,
        mut dequeue_movement_ev: EventWriter<DequeueMovementEv>,
        mut update_traversable_ev: EventWriter<UpdateTraversableEv>,
    ) {
        for interaction in interactions.iter() {
            match interaction {
                Interaction::Pressed => {
                    if let Some(unit_id) = turn_data.unit {
                        if queued_actions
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

    fn queue_attack(
        mut commands: Commands,
        mut queued_attack_root: Query<(Entity, &mut QueuedAttacksRoot)>,
        mut queue_attack_ev: EventReader<QueueAttackEv>,
    ) {
        if queue_attack_ev.is_empty() {
            return;
        }

        if let Ok((root_ent, mut root)) = queued_attack_root.single_mut() {
            for ev in queue_attack_ev.read() {
                let queued_attack_ent = commands
                    .spawn((
                        // ContainerBundle::default().with_flex_dir(FlexDirection::Row),
                        DequeueAttackButtonBundle::new(root.inner.len()),
                        children![
                            TextContainer::from_container(
                                ContainerBundle::default().with_width(60.0)
                            )
                            .with_text(ev.queued_attack.attack.get_name()),
                        ],
                    ))
                    .id();

                commands.entity(root_ent).add_child(queued_attack_ent);
                root.inner.push(queued_attack_ent);
            }
        }
    }
    fn dequeue_attack_pressed(
        turn_data: Res<TurnData>,
        interactions: Query<(&Interaction, &DequeueAttackButton), Changed<Interaction>>,
        mut dequeue_attack_ev: EventWriter<DequeueAttackEv>,
    ) {
        for (interaction, button) in interactions.iter() {
            if let Some(unit_id) = turn_data.unit {
                match interaction {
                    Interaction::Pressed => {
                        dequeue_attack_ev.write(DequeueAttackEv::new(unit_id, button.index));
                    }
                    Interaction::Hovered => {}
                    _ => {}
                }
            }
        }
    }
    fn dequeue_attack(
        mut commands: Commands,
        mut queued_movement_root: Query<&mut QueuedAttacksRoot>,
        mut buttons: Query<&mut DequeueAttackButton>,
        mut dequeue_movement_ev: EventReader<DequeueAttackEv>,
    ) {
        if dequeue_movement_ev.is_empty() {
            return;
        }
        if let Ok(mut root) = queued_movement_root.single_mut() {
            for ev in dequeue_movement_ev.read() {
                let index = ev.queued_index;
                if let Some(ent) = root.inner.remove_at(index) {
                    commands.entity(ent).despawn();
                    for mut button in buttons.iter_mut() {
                        if button.index > index {
                            button.index -= 1;
                        }
                    }
                }
            }
        }
    }
}
