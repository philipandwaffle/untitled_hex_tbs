use bevy::{
    app::{First, Plugin, PreUpdate},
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
use common::{
    actions::resource::PlayerActions,
    ui::bundle::{ContainerBundle, TextContainer},
};

use crate::{
    actions::events::{ActionEv, ActionEvType},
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
            OnEnter(GameState::Game),
            Self::spawn_ui.after(TurnUIPlugin::spawn_ui),
        );
        app.add_systems(
            First,
            (Self::dequeue_movement_pressed, Self::dequeue_attack_pressed),
        );
        app.add_systems(
            PreUpdate,
            (
                Self::handle_movement_ev,
                Self::handle_attack_ev,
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
        player_actions: Res<PlayerActions>,
    ) {
        for ev in select_unit_ev.read() {
            if let Ok((root_ent, mut queued_movements_root)) = movement_root.single_mut() {
                commands.entity(root_ent).despawn_related::<Children>();
                queued_movements_root.inner.clear();

                if let Some(unit_i) = ev.unit_i {
                    if let Some(unit_actions) = player_actions.get_unit_actions(unit_i) {
                        for m in unit_actions.movements.iter() {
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

    fn handle_movement_ev(
        mut commands: Commands,
        mut action_ev: EventReader<ActionEv>,
        mut movement_root: Query<(Entity, &mut QueuedMovementsRoot)>,
    ) {
        if let Ok((root_ent, mut movements)) = movement_root.single_mut() {
            for action in action_ev.read() {
                match &action.ev_type {
                    ActionEvType::PushMovement { movement } => {
                        let ent = commands
                            .spawn(
                                TextContainer::from_container(
                                    ContainerBundle::default().with_width(100.0),
                                )
                                .with_text(&format!("to {:?}", movement.to)),
                            )
                            .id();
                        if let Ok(mut root_commands) = commands.get_entity(root_ent) {
                            root_commands.add_child(ent);
                            movements.inner.push(ent);
                        } else {
                            commands.entity(ent).despawn();
                        }
                    }
                    ActionEvType::PopMovement => {
                        if let Some(ent) = movements.inner.pop() {
                            commands.entity(ent).despawn();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn handle_attack_ev(
        mut commands: Commands,
        mut queued_attack_root: Query<(Entity, &mut QueuedAttacksRoot)>,
        mut buttons: Query<&mut DequeueAttackButton>,
        mut action_ev: EventReader<ActionEv>,
    ) {
        if action_ev.is_empty() {
            return;
        }

        if let Ok((root_ent, mut root)) = queued_attack_root.single_mut() {
            for ev in action_ev.read() {
                match &ev.ev_type {
                    ActionEvType::PushAttack { attack } => {
                        let queued_attack_ent = commands
                            .spawn((
                                // ContainerBundle::default().with_flex_dir(FlexDirection::Row),
                                DequeueAttackButtonBundle::new(root.inner.len()),
                                children![
                                    TextContainer::from_container(
                                        ContainerBundle::default().with_width(60.0)
                                    )
                                    .with_text(attack.attack.get_name()),
                                ],
                            ))
                            .id();

                        commands.entity(root_ent).add_child(queued_attack_ent);
                        root.inner.push(queued_attack_ent);
                    }
                    ActionEvType::PopAttack { attack_i } => {
                        if let Some(ent) = root.inner.remove_at(*attack_i) {
                            commands.entity(ent).despawn();
                            for mut button in buttons.iter_mut() {
                                if button.index > *attack_i {
                                    button.index -= 1;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn dequeue_movement_pressed(
        turn_data: Res<TurnData>,
        player_actions: Res<PlayerActions>,
        interactions: Query<&Interaction, (Changed<Interaction>, With<DequeueMovementButton>)>,
        mut action_ev: EventWriter<ActionEv>,
        mut update_traversable_ev: EventWriter<UpdateTraversableEv>,
    ) {
        for interaction in interactions.iter() {
            match interaction {
                Interaction::Pressed => {
                    if let Some(unit_id) = turn_data.get_unit_id() {
                        let unit_i = &unit_id[1];
                        if player_actions
                            .actions
                            .get(&unit_i)
                            .is_none_or(|moves| moves.movements.len() == 0)
                        {
                            return;
                        }

                        action_ev.write(ActionEv {
                            unit_id,
                            ev_type: ActionEvType::PopMovement,
                        });
                        update_traversable_ev.write(UpdateTraversableEv);
                    }
                }
                _ => {}
            }
        }
    }

    fn dequeue_attack_pressed(
        turn_data: Res<TurnData>,
        interactions: Query<(&Interaction, &DequeueAttackButton), Changed<Interaction>>,
        mut dequeue_attack_ev: EventWriter<ActionEv>,
    ) {
        for (interaction, button) in interactions.iter() {
            if let Some(unit_id) = turn_data.get_unit_id() {
                match interaction {
                    Interaction::Pressed => {
                        dequeue_attack_ev.write(ActionEv {
                            unit_id,
                            ev_type: ActionEvType::PopAttack {
                                attack_i: (button.index),
                            },
                        });
                    }
                    _ => {}
                }
            }
        }
    }
}
