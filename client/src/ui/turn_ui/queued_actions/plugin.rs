use std::marker::PhantomData;

use bevy::{
    app::{First, Plugin, PreUpdate},
    asset::uuid::Uuid,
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
    ui::{FlexDirection, Interaction, Overflow, UiRect},
};
use common::{
    actions::resource::PlayerActions,
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ButtonContainer, ContainerBundle, TextContainer},
        scrolling_list::{
            component::ScrollingList, event::ListItemEv, plugin::ScrollingListPlugin,
            system_set::SpawnScrollingList,
        },
    },
};

use crate::{
    actions::events::{ActionEv, ActionEvType},
    consts::DEQUEUE_MOVEMENT_BUTTON_COLORS,
    highlight::event::UpdateTraversableEv,
    state_machine::{
        game_sm::state::GameState,
        turn_sm::{event::SelectUnitEv, resource::TurnData},
    },
    ui::turn_ui::{
        plugin::TurnUIPlugin,
        queued_actions::{
            bundle::DequeueAttackButtonBundle,
            component::{
                DequeueAttackButton, DequeueMovementButton, QueuedActionsRoot,
                QueuedAttacksListMarker, QueuedAttacksListRoot, QueuedMovementsListMarker,
                QueuedMovementsListRoot,
            },
        },
    },
};

pub struct ActionQueuePlugin;
impl Plugin for ActionQueuePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<QueuedMovementsListRoot, QueuedMovementsListMarker, usize>(
            app,
            OnEnter(GameState::Game),
            "Queued Movement",
        );
        ScrollingListPlugin::register::<QueuedAttacksListRoot, QueuedAttacksListMarker, Uuid>(
            app,
            OnEnter(GameState::Game),
            "Queued Attacks",
        );

        app.add_systems(
            OnEnter(GameState::Game),
            Self::spawn_ui
                .before(SpawnScrollingList)
                .after(TurnUIPlugin::spawn_ui),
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
                        (
                            DequeueMovementButton,
                            ButtonContainer::from_colors(DEQUEUE_MOVEMENT_BUTTON_COLORS)
                                .with_height_px(SCROLL_LINE_HEIGHT)
                                .with_border(UiRect::ZERO),
                            children![TextContainer::default().with_text("Dequeue last movement")]
                        ),
                        (QueuedMovementsListRoot, ContainerBundle::default())
                    ],
                ));

                c.with_child((
                    ContainerBundle::default()
                        .with_height(50.0)
                        .with_flex_dir(FlexDirection::Column),
                    children![
                        TextContainer::default().with_text("Selected unit's attacks"),
                        (
                            QueuedAttacksListRoot::default(),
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
        player_actions: Res<PlayerActions>,
        mut list_item_ev: EventWriter<ListItemEv<usize, QueuedMovementsListRoot>>,
    ) {
        for ev in select_unit_ev.read() {
            list_item_ev.write(ListItemEv::Clear);
            // commands.entity(root_ent).despawn_related::<Children>();
            // queued_movements_root.inner.clear();

            if let Some(unit_i) = ev.unit_i {
                if let Some(unit_actions) = player_actions.get_unit_actions(unit_i) {
                    for i in 0..unit_actions.movements.len() {
                        let ent = commands
                            .spawn(
                                TextContainer::default()
                                    .with_text(&format!("to {:?}", unit_actions.movements[i].to)),
                            )
                            .id();
                        // queued_movements_root.inner.push(ent);
                        // commands.entity(root_ent).add_child(ent);

                        list_item_ev.write(ListItemEv::Add {
                            k: i,
                            ent: ent,
                            _marker: PhantomData,
                        });
                    }
                }
            }
        }
    }

    fn handle_movement_ev(
        mut commands: Commands,
        mut movement_ev: EventReader<ActionEv>,
        movement_list_marker: Query<Option<&Children>, With<QueuedMovementsListMarker>>,
        mut list_item_ev: EventWriter<ListItemEv<usize, QueuedMovementsListRoot>>,
    ) {
        if let Ok(children) = movement_list_marker.single() {
            let mut num_queued_movements = if let Some(c) = children { c.len() } else { 0 };
            for action in movement_ev.read() {
                match &action.ev_type {
                    ActionEvType::PushMovement { movement } => {
                        let ent = commands
                            .spawn(
                                TextContainer::default()
                                    .with_text(&format!("to {:?}", movement.to)),
                            )
                            .id();

                        list_item_ev.write(ListItemEv::Add {
                            k: num_queued_movements,
                            ent: ent,
                            _marker: PhantomData,
                        });
                        num_queued_movements += 1;
                    }
                    ActionEvType::PopMovement => {
                        num_queued_movements -= 1;

                        list_item_ev.write(ListItemEv::Remove {
                            k: num_queued_movements,
                            _marker: PhantomData,
                        });
                    }
                    _ => {}
                }
            }
        }
    }

    fn handle_attack_ev(
        mut commands: Commands,
        mut action_ev: EventReader<ActionEv>,
        mut list_item_ev: EventWriter<ListItemEv<Uuid, QueuedAttacksListRoot>>,
    ) {
        if action_ev.is_empty() {
            return;
        }

        // if let Ok(list) = attack_list_marker.single() {
        for ev in action_ev.read() {
            match &ev.ev_type {
                ActionEvType::PushAttack { id, attack } => {
                    let ent =
                        commands
                            .spawn((
                                DequeueAttackButtonBundle::new(*id),
                                children![
                                    TextContainer::default().with_text(attack.attack.get_name()),
                                ],
                            ))
                            .id();

                    list_item_ev.write(ListItemEv::Add {
                        k: *id,
                        ent: ent,
                        _marker: PhantomData,
                    });
                }
                ActionEvType::PopAttack { id } => {
                    list_item_ev.write(ListItemEv::Remove {
                        k: *id,
                        _marker: PhantomData,
                    });
                }
                _ => {}
            }
        }
    }

    fn dequeue_movement_pressed(
        turn_data: Res<TurnData>,
        player_actions: Res<PlayerActions>,
        interactions: Query<&Interaction, (Changed<Interaction>, With<DequeueMovementButton>)>,
        mut dequeue_movement_ev: EventWriter<ActionEv>,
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

                        dequeue_movement_ev.write(ActionEv {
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
                                // i: button.index,
                                id: button.id,
                            },
                        });
                    }
                    _ => {}
                }
            }
        }
    }
}
