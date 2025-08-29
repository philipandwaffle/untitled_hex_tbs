use std::marker::PhantomData;

use bevy::{
    app::{Plugin, Update},
    color::Color,
    ecs::{
        children,
        event::{EventReader, EventWriter},
        schedule::IntoScheduleConfigs,
        system::Commands,
    },
    prelude::SpawnRelated,
    state::state::{OnEnter, OnExit},
    text::{JustifyText, TextLayout},
    ui::FlexDirection,
};
use common::{
    net::event::ClientEv,
    ui::{
        bundle::{ButtonContainer, ContainerBundle, TextContainer},
        plugin::CommonUIPlugin,
        scrolling_list::{
            event::ListItemEv, plugin::ScrollingListPlugin, system_set::SpawnScrollingList,
        },
    },
};

use crate::{
    state_machine::{
        game_sm::state::GameState,
        net_sm::event::{ConnectEv, DisconnectEv},
    },
    ui::{
        lobby::component::{
            ClientListMarker, ClientListRoot, ConnectButton, DisconnectButton, LobbyRoot,
        },
        plugin::UIPlugin,
    },
};

pub struct LobbyPlugin;
impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<ClientListRoot, ClientListMarker, u64>(
            app,
            OnEnter(GameState::Lobby),
            "Client List",
        );

        app.add_systems(
            OnEnter(GameState::Lobby),
            Self::spawn_ui.before(SpawnScrollingList),
        )
        .add_systems(
            OnExit(GameState::Lobby),
            UIPlugin::despawn_root::<LobbyRoot>,
        )
        .add_systems(
            Update,
            (
                Self::handle_client_event,
                CommonUIPlugin::handle_button_press::<ConnectButton, ConnectEv>,
                CommonUIPlugin::handle_button_press::<DisconnectButton, DisconnectEv>,
            ),
        );
    }
}
impl LobbyPlugin {
    fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Row);

        let right_container = ContainerBundle::default()
            .with_width(50.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Column);

        let client_list_root = (
            ClientListRoot,
            ContainerBundle::default()
                .with_width(50.0)
                .with_height(100.0)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
        );

        let buttons_root = ContainerBundle::default()
            .with_width(100.0)
            .with_height(20.0)
            .with_color(Color::hsla(90.0, 0.65, 0.65, a));

        let chat_root = ContainerBundle::default()
            .with_width(100.0)
            .with_height(80.0)
            .with_flex_dir(FlexDirection::Row)
            .with_color(Color::hsla(180.0, 0.65, 0.65, a));

        let mut button_container = ButtonContainer::menu_button();
        button_container.container = button_container
            .container
            .with_width(50.0)
            .with_height(100.0);

        commands.spawn((
            root_container,
            LobbyRoot,
            children![
                client_list_root,
                (
                    right_container,
                    children![
                        (
                            buttons_root,
                            children![
                                (
                                    ConnectButton,
                                    button_container.clone(),
                                    children![
                                        TextContainer::default().with_text("Connect").with_layout(
                                            TextLayout::new_with_justify(JustifyText::Center)
                                        )
                                    ]
                                ),
                                (
                                    DisconnectButton,
                                    button_container,
                                    children![
                                        TextContainer::default()
                                            .with_text("Disconnect")
                                            .with_layout(TextLayout::new_with_justify(
                                                JustifyText::Center
                                            ))
                                    ]
                                )
                            ]
                        ),
                        chat_root
                    ]
                )
            ],
        ));
    }

    fn handle_client_event(
        mut commands: Commands,
        mut client_ev: EventReader<ClientEv>,
        mut list_item_ev: EventWriter<ListItemEv<u64, ClientListRoot>>,
    ) {
        for ev in client_ev.read() {
            match ev {
                ClientEv::Connect(client_id) => {
                    let list_item_ent = commands
                        .spawn(TextContainer::default().with_text(&format!("Client: {client_id}")))
                        .id();

                    list_item_ev.write(ListItemEv::Add {
                        k: *client_id,
                        ent: list_item_ent,
                        _marker: PhantomData,
                    });
                }
                ClientEv::Disconnect(client_id) => {
                    list_item_ev.write(ListItemEv::Remove {
                        k: *client_id,
                        _marker: PhantomData,
                    });
                }
            }
        }
    }
}
