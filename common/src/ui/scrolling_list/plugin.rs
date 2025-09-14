use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        children,
        component::Component,
        entity::Entity,
        event::EventReader,
        hierarchy::Children,
        query::With,
        schedule::{IntoScheduleConfigs, ScheduleLabel},
        system::{Commands, Query, Res},
    },
    input::{
        ButtonInput,
        keyboard::KeyCode,
        mouse::{MouseScrollUnit, MouseWheel},
    },
    log::error,
    picking::hover::HoverMap,
    prelude::SpawnRelated,
    ui::{AlignItems, FlexDirection, JustifyContent, Overflow, ScrollPosition},
};
use std::{any::type_name, hash::Hash};

use crate::{
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ContainerBundle, TextContainer},
        scrolling_list::{
            component::ScrollingList, event::ListItemEv, system_set::SpawnScrollingList,
        },
    },
};

pub struct ScrollingListPlugin;
impl Plugin for ScrollingListPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, Self::update_scroll_position);
    }
}
impl ScrollingListPlugin {
    fn update_scroll_position(
        mut mouse_wheel_events: EventReader<MouseWheel>,
        hover_map: Res<HoverMap>,
        mut scrolled_node_query: Query<&mut ScrollPosition>,
        keyboard_input: Res<ButtonInput<KeyCode>>,
    ) {
        for mouse_wheel_event in mouse_wheel_events.read() {
            let (mut dx, mut dy) = match mouse_wheel_event.unit {
                MouseScrollUnit::Line => (
                    mouse_wheel_event.x * SCROLL_LINE_HEIGHT,
                    mouse_wheel_event.y * SCROLL_LINE_HEIGHT,
                ),
                MouseScrollUnit::Pixel => (mouse_wheel_event.x, mouse_wheel_event.y),
            };

            if keyboard_input.pressed(KeyCode::ControlLeft)
                || keyboard_input.pressed(KeyCode::ControlRight)
            {
                std::mem::swap(&mut dx, &mut dy);
            }

            for (_pointer, pointer_map) in hover_map.iter() {
                for (entity, _hit) in pointer_map.iter() {
                    if let Ok(mut scroll_position) = scrolled_node_query.get_mut(*entity) {
                        scroll_position.offset_x -= dx;
                        scroll_position.offset_y -= dy;
                    }
                }
            }
        }
    }

    fn spawn_list_root<R, M, K>(mut commands: Commands, root: Query<Entity, With<R>>, title: &str)
    where
        R: Component,
        M: Component + Default,
        K: Eq + Hash + Copy + Clone + Default + Send + Sync + 'static,
    {
        match root.single() {
            Ok(r) => {
                commands.entity(r).with_child((
                    ContainerBundle::default()
                        .with_height(100.0)
                        .with_width(100.0)
                        .with_flex_dir(FlexDirection::Column),
                    children![
                        TextContainer::default().with_text(title),
                        (
                            ScrollingList::<K>::default(),
                            M::default(),
                            ContainerBundle::default()
                                .with_flex_dir(FlexDirection::Column)
                                .with_justify_content(JustifyContent::Start)
                                .with_overflow(Overflow::scroll_y())
                        )
                    ],
                ));
            }
            Err(err) => {
                error!("Error spawning scrolling list: {err:?}");
            }
        }
    }

    fn add_remove_item<R, M, K>(
        mut commands: Commands,
        mut scrolling_list: Query<(Entity, &mut ScrollingList<K>), With<M>>,
        mut ev: EventReader<ListItemEv<K, R>>,
    ) where
        R: Component,
        M: Component + Default,
        K: Eq + Hash + Copy + Clone + Default + Send + Sync + 'static,
    {
        if ev.is_empty() {
            return;
        }

        for (list_ent, mut scrolling_list) in scrolling_list.iter_mut() {
            for ev in ev.read() {
                match ev {
                    ListItemEv::Add { k, ent, _marker } => {
                        println!("added");
                        commands.entity(list_ent).add_child(*ent);
                        scrolling_list.inner.insert(*k, *ent);
                    }
                    ListItemEv::Remove { k, _marker } => {
                        if let Some(ent) = scrolling_list.inner.remove(k) {
                            commands.entity(ent).despawn();
                        }
                    }
                    ListItemEv::Clear => {
                        commands.entity(list_ent).despawn_related::<Children>();
                    }
                }
            }
        }
    }

    pub fn register<R, M, K>(app: &mut App, spawn_schedule: impl ScheduleLabel, title: &'static str)
    where
        R: Component,
        M: Component + Default,
        K: Eq + Hash + Copy + Clone + Default + Send + Sync + 'static,
    {
        println!("spawned list root {:?}", type_name::<M>());
        app.add_event::<ListItemEv<K, R>>();
        app.add_systems(
            spawn_schedule,
            (|commands: Commands, root: Query<Entity, With<R>>| {
                Self::spawn_list_root::<R, M, K>(commands, root, title);
            },)
                .in_set(SpawnScrollingList),
        );
        app.add_systems(Update, Self::add_remove_item::<R, M, K>);
    }
}
