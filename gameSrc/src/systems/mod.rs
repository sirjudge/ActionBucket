use crate::{
    SceneState,
    game::state::GameState,
    lobby::player::{Player, PlayerConnectionType},
    systems::{
        in_game::InGamePlugin,
        lobby_client::LobbyClientPlugin,
        server::{
            ConnectionAction, PlayerConnectionMessage, ServerAction, ServerStateMessage,
        },
        main_menu::MainMenuPlugin,
    },
};
use bevy::prelude::*;

pub mod debug;
pub mod in_game;
pub mod lobby_client;
pub mod main_menu;
pub mod palette;
pub mod server;

#[derive(Message)]
pub struct SceneSwapMessage {
    next_state: SceneState,
}

impl SceneSwapMessage {
    pub fn new(next_state: SceneState) -> Self {
        SceneSwapMessage { next_state }
    }
}

#[derive(Component)]
pub struct MenuSwapPlugin;

impl Plugin for MenuSwapPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SceneSwapMessage>()
            .add_systems(Update, swap_message_reader);
    }
}

//TODO: Need to think about having some kind of save state change here
// something like prevState: InterfaceState
// Keep blindly swapping as is for now
fn swap_message_reader(
    mut message_reader: MessageReader<SceneSwapMessage>,
    state: ResMut<State<SceneState>>,
    mut next_scene_state: ResMut<NextState<SceneState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    menu_query: Query<&MainMenuPlugin>,
    lobby_query: Query<&LobbyClientPlugin>,
    in_game_query: Query<&InGamePlugin>,
    mut commands: Commands,
    mut server_state_message_writer: MessageWriter<ServerStateMessage>,
    mut player_connection_message_writer: MessageWriter<PlayerConnectionMessage>,
) {
    for message in message_reader.read() {
        // if we have the same states don't swap
        let log_message = format!("Received swap interface message: {:?}", message.next_state);
        info!(log_message);
        if &message.next_state == state.get() {
            return;
        }
        next_scene_state.set(message.next_state.clone());

        // handle current state despawn
        match state.get() {
            SceneState::MainMenu if menu_query.single().is_ok() => {
                commands.despawn_all::<With<MainMenuPlugin>>();
            }
            SceneState::InLobby if lobby_query.single().is_ok() => {
                commands.despawn_all::<With<LobbyClientPlugin>>();
            }
            SceneState::InGame if in_game_query.single().is_ok() => {
                commands.despawn_all::<With<InGamePlugin>>();
            }
            _ => (),
        }

        // spawn new stuff
        match message.next_state {
            SceneState::CreateLobby => {
                info!("Creating lobby. . .beep boop. . .");
                // set the server action state to start
                server_state_message_writer.write(ServerStateMessage {
                    server_action: ServerAction::Start,
                });

                // send message to connect the current local player
                player_connection_message_writer.write(PlayerConnectionMessage {
                    player: Player::default(),
                    connection_action: ConnectionAction::Connect,
                    connection_type: PlayerConnectionType::Local,
                });

                //TODO: Need to connect the current player to the server as well
                //TODO: maybe do some kind of wait until spawning finishes? not sure
                next_scene_state.set(SceneState::InLobby);
                next_game_state.set(GameState::Menu);
            }
            SceneState::MainMenu => {
                next_game_state.set(GameState::Menu);
            }
            SceneState::InGame => {
                next_game_state.set(GameState::MatchStarting);
            }
            _ => {
                debug!(
                    "Unhandled state change for next state hook:{:?}",
                    message.next_state
                );
                next_scene_state.set(message.next_state.clone());
            }
        }
    }
}
