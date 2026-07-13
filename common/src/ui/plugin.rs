use bevy::{
    app::{Plugin, Update},
    ecs::{
        component::Component,
        message::{Message, MessageWriter},
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::Query,
    },
    ui::{BackgroundColor, Interaction, widget::Button},
};

use crate::ui::{component::ButtonColors, scrolling_list::plugin::ScrollingListPlugin};

pub struct CommonUIPlugin;
impl Plugin for CommonUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(ScrollingListPlugin)
            .add_systems(Update, (Self::update_button_color,).chain());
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

    pub fn handle_button_press<C: Component, E: Message + Default>(
        buttons: Query<&Interaction, With<C>>,
        mut ev: MessageWriter<E>,
    ) {
        for i in buttons {
            if *i == Interaction::Pressed {
                ev.write(E::default());
            }
        }
    }
}
