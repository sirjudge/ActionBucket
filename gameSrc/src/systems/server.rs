use crate::{
    game::{fighter::Fighter, state::SceneState},
    lobby::{
        lobby_resource::ServerResource,
        player::{Player, PlayerConnectionType},
        port::PlayerPort
    },
};
use bevy::prelude::*;

pub enum ConnectionAction {
    Connect,
    Disconnect,
}

#[derive(Message)]
pub struct PlayerCharacterChangeMessage {
    pub player_port: PlayerPort,
    pub fighter: Fighter,
}

#[derive(Message)]
pub struct PlayerConnectionMessage {
    pub player: Player,
    pub connection_action: ConnectionAction,
    pub connection_type: PlayerConnectionType,
}

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ServerState {
    Starting,
    Started,
    Stopped,
    Stopping,
}

#[derive(Message)]
pub struct ServerStateMessage {
    pub server_action: ServerAction,
}

#[derive(Debug)]
pub enum ServerAction {
    Start,
    Stop,
}

//TODO: Need to come back and start filling this in. The lobby scene should be responsible for
//handling player client side interactions and this server will serve as the actual behind the
//scenes brain for the hosting and port management and all that jazz
// the server should have support for both remote AND local players within the same server so
// multiple people can play on the same computer or everyone can be on their own machine
#[derive(Component)]
pub struct ServerPlugin;

/// Responsible for starting the lobby server which handles the networking, channels, and all that.
/// NOTE: the plugin build() method uses `Lobby::Default()` when initializing
impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        let default_lobby = ServerResource::default();
        info!("Created default lobby:{:?}", default_lobby);

        app.insert_resource::<ServerResource>(default_lobby)
            .add_message::<ServerStateMessage>()
            .insert_state(ServerState::Stopped);

        app.add_message::<PlayerConnectionMessage>()
            .add_message::<PlayerCharacterChangeMessage>();

        app.add_systems(
            Update,
            (
                Self::player_connection_message_reader,
                Self::player_character_change_reader,
            )
                .run_if(in_state(SceneState::InLobby)),
        );

        app.add_systems(Update, Self::server_state_chagne_message_reader);
    }
}

impl ServerPlugin {
    fn server_state_chagne_message_reader(
        mut state_reader: MessageReader<ServerStateMessage>,
        current_server_state: Res<State<ServerState>>,
        mut next_server_state: ResMut<NextState<ServerState>>,
    ) {
        for message in state_reader.read() {
            info!(
                "Got server action message to do action:{:?}",
                message.server_action
            );
            match current_server_state.get() {
                ServerState::Stopped => match message.server_action {
                    ServerAction::Start => {
                        next_server_state.set(ServerState::Starting);
                        //TODO: Do server stuff here maybe
                        next_server_state.set(ServerState::Started);
                    }
                    ServerAction::Stop => {
                        info!(
                            "Server already in stopped state, no need to stop again. Returning early"
                        );
                        return;
                    }
                },
                ServerState::Started => match message.server_action {
                    ServerAction::Start => {
                        info!(
                            "Server already in started state, no need to start again. Returning early"
                        );
                        return;
                    }
                    ServerAction::Stop => {
                        next_server_state.set(ServerState::Stopping);
                        todo!("Need to despawn and stop stuff");
                    }
                },
                _ => {
                    info!(
                        "current server state in action state, no work needed:{:?}",
                        current_server_state.get()
                    );
                }
            }
        }
    }

    /// Message reader for the `PlayerConnectionMessage`. Upon a received message
    /// checks if it's a player connection or disconnection and performs the appropriate actions
    fn player_connection_message_reader(
        mut connection_message_reader: MessageReader<PlayerConnectionMessage>,
        mut lobby: ResMut<ServerResource>,
    ) {
        for message in connection_message_reader.read() {
            match message.connection_action {
                ConnectionAction::Connect => {
                    info!(
                        "Processing player connection for player:{:?}",
                        message.player
                    );
                    lobby.add_player_to_available_port(&message.player, &message.connection_type);
                }
                ConnectionAction::Disconnect => {
                    info!(
                        "Processing player disconnection for player:{:?}",
                        message.player
                    );
                    match lobby.disconnect_player_with_player(&message.player) {
                        Ok(_) => {
                            info!("Successfully disconnected player from lobby");
                        }
                        Err(error) => {
                            error!("failed disconnecting player from lobby:{:?}", error);
                        }
                    }
                }
            }
        }
    }

    fn player_character_change_reader(
        mut lobby: ResMut<ServerResource>,
        mut player_change_message_reader: MessageReader<PlayerCharacterChangeMessage>,
    ) {
        for message in player_change_message_reader.read() {
            lobby
                .port_player_map
                .entry(message.player_port.clone())
                .and_modify(|player_option| match player_option {
                    Some(player) => {
                        player.selected_fighter = Some(message.fighter);
                    }
                    None => {
                        error!(
                            "Could not map Player from player port:{:?}",
                            message.player_port.clone()
                        );
                    }
                });
        }
    }
}
