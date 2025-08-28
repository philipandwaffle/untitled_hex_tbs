use bevy::{
    app::{Plugin, Update},
    ecs::{
        component::Component,
        event::{Event, EventReader, EventWriter},
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::{Query, Res},
    },
    input::{
        ButtonInput,
        keyboard::KeyCode,
        mouse::{MouseScrollUnit, MouseWheel},
    },
    picking::hover::HoverMap,
    ui::{BackgroundColor, Interaction, ScrollPosition, widget::Button},
};

use crate::{consts::SCROLL_LINE_HEIGHT, ui::component::ButtonColors};

pub struct CommonUIPlugin;
impl Plugin for CommonUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            Update,
            (Self::update_button_color, Self::update_scroll_position).chain(),
        );
    }
}
impl CommonUIPlugin {
    fn update_button_color(
        mut interaction_query: Query<
            (&Interaction, &mut BackgroundColor, &ButtonColors),
            (Changed<Interaction>, With<Button>),
        >,
    ) {
        for (interaction, mut background_color, colors) in &mut interaction_query {
            match *interaction {
                Interaction::Pressed => {
                    *background_color = BackgroundColor(colors.press);
                }
                Interaction::Hovered => {
                    *background_color = BackgroundColor(colors.hover);
                }
                Interaction::None => {
                    *background_color = BackgroundColor(colors.normal);
                }
            }
        }
    }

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

    pub fn handle_button_press<C: Component, E: Event + Default>(
        buttons: Query<&Interaction, With<C>>,
        mut ev: EventWriter<E>,
    ) {
        for i in buttons {
            if *i == Interaction::Pressed {
                ev.write(E::default());
            }
        }
    }
}
