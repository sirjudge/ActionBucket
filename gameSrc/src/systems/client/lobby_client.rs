use crate::game::fighter_data_loader::get_fighter_list;
use crate::systems::client::player::PlayerConnectionType;
use crate::systems::inputs::controller_port::PlayerControllerPort;
use crate::{
    UiState,
    systems::{
        SceneSwapMessage,
        server::{
            server::{PlayerCharacterChangeMessage, PlayerConnectionMessage},
            server_resource::ServerResource,
            server_state::{ConnectionAction, ServerState},
        },
    },
    ui::button::spawn_button,
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};
use chrono::Local;
use chrono::TimeDelta;
use chrono::prelude::*;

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
struct QuitToMainMenuButton;
#[derive(Component)]
struct MatchSettingsButton;
#[derive(Component)]
pub struct LobbyClientPlugin;

#[derive(Component)]
struct LobbyUi;

/// Struct that contains configuration settings and the serverLobby struct. This is used to display
/// the lobby and in game scenes as well as update and sync with/to the lobby server
#[derive(Resource, Default)]
pub struct LocalLobbyConfiguration {
    pub local_lobby: Option<ServerResource>,
    pub synced_server_lobby: Option<ServerResource>,
    pub last_synced_time: DateTime<Local>,
    pub hosted_locally: bool,
}

impl Plugin for LobbyClientPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(LocalLobbyConfiguration::default());
        app.add_systems(
            Update,
            (
                Self::display_toggle_on_state_update,
                Self::sync_server_lobby,
            ),
        );
    }
}

impl LobbyClientPlugin {
    /// If the last synced time is greater than the sync time minutes ago
    /// resync the local lobby to the `LocalLobbyConfiguration`
    fn sync_server_lobby(
        mut local_lobby: ResMut<LocalLobbyConfiguration>,
        server_lobby: Res<ServerResource>,
        server_state: Res<State<ServerState>>,
    ) {
        let sync_offset = Local::now() - TimeDelta::seconds(15);
        let sync_offset_met = local_lobby.last_synced_time < sync_offset;

        // if it's time to sync or we haven't already synced the lobby
        let should_sync = sync_offset_met || local_lobby.synced_server_lobby.is_none();
        if !should_sync {
            return;
        } else {
            info!("server sync conditions me");
        }

        let mut synced = false;
        if local_lobby.hosted_locally {
            if server_state.get() == &ServerState::Started {
                info!("Server is in started state and hosted locally");
                local_lobby.synced_server_lobby = Some(server_lobby.into_inner().clone());
                synced = true;
            } else {
                //Note: This is a very bad state to be in so an explicit crash is
                //for the best for now. 
                panic!(
                    "Expected server state to be started when syncing local server and lobby server"
                );
            }
        } else {
            match Self::get_server_lobby() {
                Ok(lobby) => {
                    info!("successfully retrieved server lobby");
                    local_lobby.synced_server_lobby = Some(lobby);
                    synced = true;
                }
                Err(error) => {
                    error!("Could not sync server lobby :{:?}", error);
                }
            }
        }

        if synced {
            info!("executed sync with server");
            local_lobby.last_synced_time = Local::now();
        }
    }

    /// sends a request to the game server and retrieves the server's configured state to ensure all
    /// is properly synced between server and client
    fn get_server_lobby() -> Result<ServerResource, String> {
        //TODO: need to actually implement the retrieval of the server lobby configuration via
        //actual network magic
        let default_lobby = ServerResource::default();
        Ok(default_lobby)
    }

    /// Reads the current value of the `SceneState` and toggles/despawns 
    /// the lobby accordingly
    fn display_toggle_on_state_update(
        mut commands: Commands,
        interface_state: ResMut<State<UiState>>,
        lobby_query: Query<Entity, With<LobbyUi>>,
        local_lobby: ResMut<LocalLobbyConfiguration>
    ) {
        match lobby_query.single() {
            Ok(lobby_ui) => {
                // lobby UI is already spawned and we're still in the
                // same lobby state, no work required
                if interface_state.get() == &UiState::InLobby {
                    return;
                }

                if interface_state.get().ne(&UiState::InLobby) {
                    commands.entity(lobby_ui).despawn();
                    debug!("Successfully despawned lobby menu");
                }
            }
            Err(error) => {
                // if we get an error extracting the menu and we're not supposed
                // to be in the lobby menu then no work required
                if interface_state.get().ne(&UiState::InLobby) {
                    return;
                }

                // if we couldn't find the interface and we're in the lobby
                // we should log error and spawn
                warn!(
                    "interface state is in lobby but could not find lobby menu:{:?}",
                    error
                );
                Self::spawn_lobby(commands, local_lobby);
            }
        }
    }

    fn spawn_lobby(
        mut commands: Commands,
        mut local_lobby: ResMut<LocalLobbyConfiguration>
    ) {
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

                //TODO: Need to bring players in here?
                let fighter_data = get_fighter_list();
                let action_bucket_1 = fighter_data[&1i16];
                let action_bucket_2 = fighter_data[&2i16];
                let action_bucket_3 = fighter_data[&3i16];
                let action_bucket_4 = fighter_data[&4i16];
                parent.spawn((
                        ActionBucket1Button,
                        spawn_button("Action Bucket 1"),
                        Name::new("ActionBucket1"),
                        observe(move |_activate: On<Activate>, mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage> | {
                            info!("action bucket 1 selected");
                            player_change_message_writer.write(PlayerCharacterChangeMessage {
                                player_port: PlayerControllerPort::One,
                                fighter: action_bucket_1,
                            });
                        }),
                ));
                parent.spawn((
                        ActionBucket2Button,
                        spawn_button("Action Bucket 2"),
                        Name::new("ActionBucket2"),
                        observe(move |_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                            info!("action bucket 2 selected");
                            player_change_message_writer.write(PlayerCharacterChangeMessage {
                                player_port: PlayerControllerPort::One,
                                fighter: action_bucket_2,
                            });
                        }),
                ));
                parent.spawn((
                        ActionBucket3Button,
                        Name::new("ActionBucket3"),
                        spawn_button("Action Bucket 3"),
                        observe(move |_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                            info!("action bucket 3 selected");
                            player_change_message_writer.write(PlayerCharacterChangeMessage {
                                player_port: PlayerControllerPort::One,
                                fighter: action_bucket_3,
                            });
                        }),
                ));
                parent.spawn((
                        ActionBucket4Button,
                        Name::new("ActionBucket4"),
                        spawn_button("Action Bucket 4"),
                        observe(move |_activate: On<Activate> , mut player_change_message_writer: MessageWriter<PlayerCharacterChangeMessage>| {
                            info!("action bucket 4 selected");
                            player_change_message_writer.write(PlayerCharacterChangeMessage {
                                player_port: PlayerControllerPort::One,
                                fighter: action_bucket_4,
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
                                    .write(SceneSwapMessage { next_state: UiState::InGame});
                                }),
                    ));

                    parent.spawn((
                            MatchSettingsButton,
                            spawn_button("Change Match Settings"),
                            Name::new("MatchSettingsButton"),
                            observe(|_activate: On<Activate>, mut message_writer: MessageWriter<SceneSwapMessage> | {
                                info!("settings button pushed");
                                message_writer
                                    .write(SceneSwapMessage { next_state: UiState::Settings});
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
                                lobby: Res<ServerResource>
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

                                    scene_swap_message_writer.write(SceneSwapMessage {next_state:UiState:: MainMenu});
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
    use super::*;

    #[test]
    fn default_lobby_config_has_unsynced_lobby() {
        let lobby = LocalLobbyConfiguration::default();
        assert!(lobby.synced_server_lobby.is_none());
    }
}
