use std::{
    collections::VecDeque,
};
use chrono::TimeDelta;
use chrono::prelude::*;
use chrono::Local;
use crate::{
    SceneState, lobby::{
        lobby_resource::ServerLobby,
        player::{PlayerConnectionType},
    }, systems::{
        SceneSwapMessage,
        lobby_server::{ConnectionAction, PlayerCharacterChangeMessage, PlayerConnectionMessage},
    }, ui::components::spawn_button,
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

#[derive(Component)]
struct ActionBucket1Button;
#[derive(Component)]
struct ActionBucket2Button;
#[derive(Component)]
struct ActionBucket3Button;
#[derive(Component)]
struct ActionBucket4Button;
#[derive(Component)]
struct StartMatchButton;
#[derive(Component)]
struct MatchSettingsButton;
#[derive(Component)]
struct QuitToMainMenuButton;

#[derive(Component)]
pub struct LobbyClientPlugin;


#[derive(Resource, Default)]
pub struct LocalLobbyConfiguration {
    pub local_lobby: Option<ServerLobby>,
    pub synced_server_lobby: Option<ServerLobby>,
    pub last_synced_time: DateTime<Local>,
    pub hosted_locally: bool
}

#[derive(Component)]
pub struct LobbyUi;

impl Plugin for LobbyClientPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(LocalLobbyConfiguration::default());
        app.add_systems(Update, (Self::display_toggle_on_state_update, Self::sync_server_lobby));
    }
}

impl LobbyClientPlugin {
    fn should_resync_with_server(last_synced_time: &DateTime<Local>, local_lobby: &Option<ServerLobby>) -> bool {
        if local_lobby.is_none(){
            info!("local lobby is not already set");
            return true;
        }

        let sync_offset = Local::now() - TimeDelta::seconds(15);
        let last_synced_longer_than_offset = last_synced_time < &sync_offset;
        if last_synced_longer_than_offset {
            info!("local lobby has not been synced longer than offset returning true");
            true
        }
        else {
            false
        }
    }

    /// If the last synced time is greater than the sync time minutes ago 
    /// resync the local lobby
    fn sync_server_lobby(mut local_lobby: ResMut<LocalLobbyConfiguration>, mut server_lobby: ResMut<ServerLobby>){
        if !Self::should_resync_with_server(&local_lobby.last_synced_time, &local_lobby.local_lobby){
            return;
        }

        info!("executing sync with server");
        local_lobby.last_synced_time = Local::now();


        if local_lobby.hosted_locally {
            //get local server lobby configuration
            // let server_lobby = Lobby::default();
            // local_lobby.local_lobby = Some(default_lobby);
        }
        else {
            //TODO: need to actually get this sync done
            let default_lobby = ServerLobby::default();
            local_lobby.local_lobby = Some(default_lobby);
        }
    }

    fn display_toggle_on_state_update(
        mut commands: Commands,
        interface_state: ResMut<State<SceneState>>,
        lobby_query: Query<Entity, With<LobbyUi>>,
        player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>,
    ) {
        match lobby_query.single() {
            Ok(lobby_ui) => {
                // lobby UI is already spawned and we're still in the
                // same lobby state, no work required
                if interface_state.get() == &SceneState::InLobby {
                    return;
                }

                if interface_state.get().ne(&SceneState::InLobby) {
                    commands.entity(lobby_ui).despawn();
                    debug!("Successfully despawned lobby menu");
                }
            }
            Err(error) => {
                // if we get an error extracting the menu and we're not supposed
                // to be in the lobby menu then no work required
                if interface_state.get().ne(&SceneState::InLobby) {
                    return;
                }

                // if we couldn't find the interface and we're in the lobby
                // we should log error and spawn
                warn!(
                    "interface state is in lobby but could not find lobby menu:{:?}",
                    error
                );
                Self::spawn_lobby(commands);
            }
        }
    }

    fn spawn_lobby(mut commands: Commands) {
        commands
            .spawn((
                Node {
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    column_gap: px(10),
                    ..default()
                },
                LobbyUi,
            ))
            .with_children(|parent| {
                parent.spawn((
                    ActionBucket1Button,
                    spawn_button("Action Bucket 1"),
                    Name::new("ActionBucket1"),
                    observe(|_activate: On<Activate>, mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage> | {
                        info!("action bucket 1 selected");
                    }),
                ));
                parent.spawn((
                    ActionBucket2Button,
                    spawn_button("Action Bucket 2"),
                    Name::new("ActionBucket2"),
                    observe(|_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                        info!("action bucket 2 selected");
                    }),
                ));
                parent.spawn((
                    ActionBucket3Button,
                    Name::new("ActionBucket3"),
                    spawn_button("Action Bucket 3"),
                    observe(|_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                        info!("action bucket 3 selected");
                    }),
                ));
                parent.spawn((
                    ActionBucket4Button,
                    Name::new("ActionBucket4"),
                    spawn_button("Action Bucket 3"),
                    observe(|_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                        info!("action bucket 4 selected");
                        player_change_message_writer.write(PlayerCharacterChangeMessage {
                            player_port: todo!(),
                            fighter: todo!() 
                        });
                    }),
                ));

                parent
                    .spawn((Node {
                        width: percent(75),
                        height: percent(20),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Row,
                        row_gap: px(10),
                        column_gap: px(10),
                        ..default()
                    },))
                    .with_children(|parent| {
                        parent.spawn((
                            StartMatchButton,
                            spawn_button("Start Game"),
                            Name::new("StartGameButton"),
                            observe(|_activate: On<Activate>, mut message_writer: MessageWriter<SceneSwapMessage> | {
                                info!("Start game button pushed");
                                message_writer
                                    .write(SceneSwapMessage { next_state: SceneState::InGame});
                            }),
                        ));

                        parent.spawn((
                            MatchSettingsButton,
                            spawn_button("Change Match Settings"),
                            Name::new("MatchSettingsButton"),
                            observe(|_activate: On<Activate>, mut message_writer: MessageWriter<SceneSwapMessage> | {
                                info!("settings button pushed");
                                message_writer
                                    .write(SceneSwapMessage { next_state: SceneState::Settings});
                            }),
                        ));

                        parent.spawn((
                            QuitToMainMenuButton,
                            spawn_button("Quit to Main Menu"),
                            Name::new("QuitToMenuButton"),
                            observe(|
                                _activate: On<Activate>,
                                mut scene_swap_message_writer: MessageWriter<SceneSwapMessage>,
                                mut player_connection_message_writer: MessageWriter<PlayerConnectionMessage>,
                                lobby: Res<ServerLobby>
                            | {
                                info!("quit to menu button pushed");

                                for index in 0..lobby.local_ports.len() {
                                    let player_port_to_disconnect = &lobby.local_ports[index];
                                    if let Some(player_option) = lobby.port_player_map.get(player_port_to_disconnect) && let Some(player) = player_option {
                                        let disconnect_message = PlayerConnectionMessage {
                                            player: player.clone(),
                                            connection_action: ConnectionAction::Disconnect,
                                            connection_type: PlayerConnectionType::Local
                                         };
                                        player_connection_message_writer.write(disconnect_message);
                                       }
                                }

                                scene_swap_message_writer.write(SceneSwapMessage {next_state:SceneState:: MainMenu});
                                //TODO: need to see if locally connected player port is also
                                //hosting the lobby and quit the server accordingly 
                            }),
                        ));
                    });
            });
    }
}

#[cfg(test)]
mod lobby_client_tests {
    use super:: *;

    #[test]
    fn default_lobby_config_has_unsynced_lobby(){
        let lobby_config = LocalLobbyConfiguration::default();
        assert!(lobby_config.synced_server_lobby.is_none());
    }
}
