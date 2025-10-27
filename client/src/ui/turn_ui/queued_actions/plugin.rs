use std::ops::Sub;

use bevy::{
    app::{First, Plugin, PreUpdate, Update},
    asset::uuid::Uuid,
    ecs::{
        children,
        entity::Entity,
        event::{EventReader, EventWriter},
        hierarchy::Children,
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res},
    },
    prelude::SpawnRelated,
    state::{condition::in_state, state::OnEnter},
    ui::{FlexDirection, Interaction, Overflow, UiRect},
};
use bevy_inspector_egui::egui::debug_text::print;
use common::{
    actions::resource::PlayerActions,
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ButtonContainer, ContainerBundle, TextContainer},
        scrolling_list::{
            event::ListItemEv, plugin::ScrollingListPlugin, system_set::SpawnScrollingList,
        },
    },
};

use crate::{
    actions::events::{ActionEv, ActionEvType},
    consts::DEQUEUE_MOVEMENT_BUTTON_COLORS,
    highlight::event::UpdateTraversableEv,
    state_machine::{
        game_sm::state::GameState,
        turn_sm::{
            event::{NextTurnEv, SelectUnitEv},
            resource::TurnData,
            state::TurnState,
        },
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
            (
                Self::dequeue_movement_pressed.run_if(in_state(TurnState::QueueMovement)),
                Self::dequeue_attack_pressed,
            ),
        );
        app.add_systems(
            PreUpdate,
            (
                Self::handle_movement_ev,
                Self::handle_attack_ev,
                Self::change_unit,
            ),
        )
        .add_systems(Update, Self::handle_reset_turn);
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
        mut queued_movement_list_ev: EventWriter<ListItemEv<usize, QueuedMovementsListRoot>>,
        mut queued_attacks_list_ev: EventWriter<ListItemEv<Uuid, QueuedAttacksListRoot>>,
    ) {
        for ev in select_unit_ev.read() {
            queued_movement_list_ev.write(ListItemEv::Clear);
            queued_attacks_list_ev.write(ListItemEv::Clear);

            if let Some(unit_i) = ev.unit_i {
                if let Some(unit_actions) = player_actions.get_unit_actions(unit_i) {
                    for i in 0..unit_actions.movements.len() {
                        let ent = commands
                            .spawn(
                                TextContainer::default()
                                    .with_text(&format!("to {:?}", unit_actions.movements[i].to)),
                            )
                            .id();

                        queued_movement_list_ev.write(ListItemEv::new_add(i, ent));
                    }
                    for (id, queued_a) in unit_actions.attacks.iter() {
                        let ent = commands
                            .spawn((
                                DequeueAttackButtonBundle::new(*id),
                                children![
                                    TextContainer::default().with_text(queued_a.attack.get_name()),
                                ],
                            ))
                            .id();

                        queued_attacks_list_ev.write(ListItemEv::new_add(*id, ent));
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

                        list_item_ev.write(ListItemEv::new_add(num_queued_movements, ent));
                        num_queued_movements += 1;
                    }
                    ActionEvType::PopMovement => {
                        num_queued_movements -= 1;

                        list_item_ev.write(ListItemEv::new_remove(num_queued_movements));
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

                    list_item_ev.write(ListItemEv::new_add(*id, ent));
                }
                ActionEvType::PopAttack { id } => {
                    list_item_ev.write(ListItemEv::new_remove(*id));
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

                        // No queued movements
                        if player_actions
                            .actions
                            .get(&unit_i)
                            .is_none_or(|unit_actions| unit_actions.movements.len() == 0)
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
                            ev_type: ActionEvType::PopAttack { id: button.id },
                        });
                    }
                    _ => {}
                }
            }
        }
    }

    fn handle_reset_turn(
        mut ev: EventReader<NextTurnEv>,
        mut clear_movement_ev: EventWriter<ListItemEv<usize, QueuedMovementsListRoot>>,
        mut clear_attacks_ev: EventWriter<ListItemEv<Uuid, QueuedAttacksListRoot>>,
    ) {
        if ev.is_empty() {
            return;
        }
        ev.clear();

        clear_movement_ev.write(ListItemEv::Clear);
        clear_attacks_ev.write(ListItemEv::Clear);
    }
}
