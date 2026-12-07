use crate::systems::{
    client::player::{Player, PlayerConnectionType},
    inputs::controller_port::PlayerControllerPort
};
use bevy::{platform::collections::HashMap, prelude::*};
use std::fmt::Display;
use strum::IntoEnumIterator;
use uuid::Uuid;

//TODO: Reconsider this at some point in the future but I think
// a hard cap for now is a good idea to help prevent unexpected scaling problems
// when there doesn't need to be. The idea is for lobby's to not be that large so
// a cap to help keep that design in mind is I think an okay compromise.
// Only thing to think or add is a way to configure this value.
const MAX_PLAYERS_IN_GAME: i8 = 8;
const MAX_PLAYERS_IN_LOBBY: i8 = 16;

#[derive(Default, Component, Clone, Debug, PartialEq)]
pub enum MatchEndConditionType {
    #[default]
    Lives,
    Time,
}

#[derive(Resource, Clone, Debug)]
pub struct ServerResource {
    pub total_players_allowed_in_lobby: i8,
    pub total_players_allowed_in_game: i8,
    pub game_type: MatchEndConditionType,
    pub port_player_map: HashMap<PlayerControllerPort, Option<Player>>,
    pub hosting_port: PlayerControllerPort,
    //TODO: need to come back and re-evalue this for now but
    // since we don't have that many ports and rust is *fast*
    // I think this is a fine trade off
    pub local_ports: Vec<PlayerControllerPort>,
    pub remote_ports: Vec<PlayerControllerPort>,
    //TODO: need to add this at a later point
    pub lobby_id: Uuid,
    pub lobby_password: Option<String>,
}

impl Display for ServerResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let connection_limit_string = format!(
            "lobby player cap: {} game player cap:{} ",
            self.total_players_allowed_in_lobby, self.total_players_allowed_in_game
        );
        let player_list_details_string = format!(
            "Total ports initialized: {:?}",
            self.port_player_map.keys().count()
        );

        let mut player_list_string: String = Default::default();
        for (port, player_option) in self.port_player_map.iter() {
            match player_option {
                Some(player) => {
                    let player_string = format!("port:{:?} player:{:?}", port, player);
                    player_list_string.push_str(&player_string);
                }
                None => {
                    let no_player_string = format!("port:{:?} has no player", port);
                    player_list_string.push_str(&no_player_string);
                }
            }
        }

        write!(
            f,
            "{}\n,{}\n,{}\n, {}\n",
            connection_limit_string,
            player_list_details_string,
            stringify!(game_type),
            player_list_string
        )
    }
}

impl ServerResource {
    ///NOTE: This default setting is always assuming the first player
    ///will ALWAYS be in port 1. If this changes this should be re-examined
    pub(crate) fn default() -> Self {
        let mut return_lobby = ServerResource {
            total_players_allowed_in_lobby: MAX_PLAYERS_IN_LOBBY,
            total_players_allowed_in_game: MAX_PLAYERS_IN_GAME,
            game_type: MatchEndConditionType::Lives,
            port_player_map: HashMap::new(),
            hosting_port: PlayerControllerPort::One,
            local_ports: Vec::new(),
            remote_ports: Vec::new(),
            lobby_id: Uuid::new_v4(),
            lobby_password: None,
        };

        return_lobby.initialize_port_mapping();

        return_lobby
    }

    pub fn update_password(&mut self, password: &str) {
        if password.is_empty() {
            warn!("Password field is empty");
        }
        self.lobby_password = Some(password.to_string());
    }

    /// Retrieves the first available port with the player set as `None` in
    /// order from port 1 -> final port
    pub fn find_first_available_port(&mut self) -> Option<PlayerControllerPort> {
        if self.port_player_map.is_empty() {
            error!("Player list is currently uninitialized");
            return None;
        }

        PlayerControllerPort::iter().find(|port| {
            info!("looking through port: {:?}", port);
            self.port_player_map.contains_key(port) && self.port_player_map[port].is_none()
        })
    }

    /// Adds the passed in player to the `port_player_map` hash map
    pub(crate) fn add_player_to_available_port(
        &mut self,
        player: &Player,
        connection_type: &PlayerConnectionType,
    ) {
        let port = Self::find_first_available_port(self);
        match port {
            Some(port) => {
                // verify we don't already have a player connected to the returned port
                if matches!(self.port_player_map.get(&port), Some(Some(_))) {
                    error!(
                        "Could not connect to Port {:?} because it's already occupied",
                        port
                    );
                    return;
                }

                // and add the port to the local or remote connection list
                match connection_type {
                    PlayerConnectionType::Local => {
                        self.local_ports.push(port.clone());
                    }
                    PlayerConnectionType::Remote => {
                        self.remote_ports.push(port.clone());
                    }
                    PlayerConnectionType::Unconnected => todo!(),
                    PlayerConnectionType::Host => todo!(),
                }

                // register the player to the port map
                self.port_player_map.entry(port).and_modify(|player_value| {
                    let mut updated_player = player.clone();
                    updated_player.player_connection_id = Some(Uuid::new_v4());
                    *player_value = Some(updated_player);
                });
            }
            None => {
                error!("Could not add player to port because no player ports were marked as open");
            }
        }
    }

    /// Using the passed in player, finds the first player that matches the
    /// connection ID of that player and disconnects it from it's associated
    /// port.
    /// NOTE: At the comparison core we're overwriting the `.eq()`
    /// method in the `Player` struct impl. This means no further checks are being done at the moment
    pub(crate) fn disconnect_player_with_player(
        &mut self,
        player_to_disconnect: &Player,
    ) -> Result<(), &str> {
        //TODO: Need to figure out how to remove a player by their player instead of their port
        // maybe assign unique UUID or something? idk
        match player_to_disconnect.player_connection_id {
            Some(id) => {
                info!("player has connection id Id:{}", id);

                let mut port_to_disconnect: Option<PlayerControllerPort> = None;
                for port in PlayerControllerPort::iter() {
                    self.port_player_map
                        .entry(port.clone())
                        .and_modify(|player_option| {
                            if let Some(player) = player_option
                                && player.eq(&player_to_disconnect)
                            {
                                port_to_disconnect = Some(port);
                            }
                        });
                    if port_to_disconnect.is_some() {
                        break;
                    }
                }
                match port_to_disconnect {
                    Some(found_port) => {
                        self.disconnect_player_with_port(&found_port);
                        Ok(())
                    }
                    None => Err("Could not find port to disconnect player from"),
                }
            }
            None => Err("Could not disconnect player because player has no player id"),
        }
    }

    /// disconnects the player attached to the associated port
    pub(crate) fn disconnect_player_with_port(&mut self, player_port: &PlayerControllerPort) {
        if player_port == &self.hosting_port {
            error!(
                "Current player is hosting the lobby and the functionality to pass along the lobby to a new player is not yet implemented"
            );
            return;
        }

        self.port_player_map
            .entry(player_port.clone())
            .and_modify(|player| {
                *player = None;
            });
    }

    /// If the current player port map is empty (ie. not initialized already), loop over the max
    /// players in the lobby
    fn initialize_port_mapping(&mut self) {
        if !self.port_player_map.is_empty() {
            error!("Port mapping table is already initialized and is non-empty, returning early");
            return;
        }

        let max_players_usize = usize::try_from(MAX_PLAYERS_IN_LOBBY).unwrap_or_else(|error| {
            warn!(
                "error occurred parsing max players in lobby const:{:?}",
                error
            );
            16
        });

        if self.port_player_map.keys().count() > 0 {
            warn!("Player list already has keys and is already initialized. Exiting init early");
            return;
        }

        if self.port_player_map.keys().count() > max_players_usize {
            error!(
                "Detected more players than MAX_PLAYERS_IN_LOBBY ceiling parameter. Existing init early"
            );
            return;
        }

        for i in 1..max_players_usize {
            let i8_i = match i8::try_from(i) {
                Ok(i8_int) => i8_int,
                Err(error) => {
                    panic!(
                        "Could not parse i8 from port number {} due to error:{:?}",
                        i, error
                    );
                }
            };

            //TODO: I think this will break if we have a port outside of the
            //enums I've added, probably should have some better way to handle
            //out of bounds or just maybe initialize a big number worth of ports?
            match PlayerControllerPort::i8_to_port(&i8_i) {
                Ok(port) => {
                    self.port_player_map.insert(port, None);
                }
                Err(error) => {
                    panic!("Failed parsing player port:{:?}", error);
                }
            }
        }
    }
}

#[cfg(test)]
mod game_lobby_struct_test {
    use super::*;

    #[test]
    fn lobby_default_init() {
        let lobby = ServerResource::default();
        assert_eq!(
            lobby.total_players_allowed_in_game, MAX_PLAYERS_IN_GAME,
            "expected total players in game to equal MAX_PLAYERS_IN_GAME but was {:?} instead",
            lobby.total_players_allowed_in_game
        );
        assert_eq!(
            lobby.total_players_allowed_in_lobby, MAX_PLAYERS_IN_LOBBY,
            "expected total player in lobby to be MAX_PLAYERS_IN_LOBBY {:?} instead",
            lobby.total_players_allowed_in_lobby
        );
        assert_eq!(
            lobby.game_type,
            MatchEndConditionType::Lives,
            "Expected default lobby game type to be lives{:?} instead",
            lobby.game_type
        );
        assert!(
            !lobby.port_player_map.is_empty(),
            "Expected player port map to be initialized but was empty"
        );
    }

    #[test]
    fn lobby_initialization_method_successfully_inits_ports_with_no_players() {
        let lobby = ServerResource::default();
        assert!(
            !lobby.port_player_map.is_empty(),
            "expected player port map to be initialized but was empty instead"
        );
        assert!(
            lobby.port_player_map.keys().count() > 0,
            "expected player port map keys to be a positive non-zero count but was {:?} instead",
            lobby.port_player_map.keys().count()
        );
        //Note: Similar to the note within the source code, this is an
        //explicit assumption I'm making at the moment because it's a small debt
        //to simplify things down the line
        assert_eq!(lobby.hosting_port, PlayerControllerPort::One);
        assert!(lobby.lobby_password.is_none());
        assert!(!lobby.lobby_id.is_nil());
    }

    #[test]
    fn find_first_available_port() {
        let mut lobby = ServerResource::default();
        match lobby.find_first_available_port() {
            Some(port) => {
                assert_eq!(
                    port,
                    PlayerControllerPort::One,
                    "expected open port to be player 1 but found {:?}",
                    port
                );
            }
            None => {
                panic!("expected to find open port but returned none instead");
            }
        }
    }

    #[test]
    fn lobby_format_method_runs_without_error() {
        let lobby = ServerResource::default();
        let lobby_string = format!("{:?}", lobby);
        assert!(
            !lobby_string.is_empty(),
            "expected lobby string to be a non empty string but it was"
        );
    }

    #[test]
    fn add_local_player_to_empty_list_sets_first_port() {
        // initialize lobby
        let mut lobby = ServerResource::default();

        // add player to lobby as local connection
        let player = Player::default();
        lobby.add_player_to_available_port(&player, &PlayerConnectionType::Local);

        assert!(
            !lobby.local_ports.is_empty(),
            "expected local port mappings to not be empty"
        );
        assert_eq!(
            lobby.local_ports.len(),
            1,
            "expected local port length of 1 but was {:?} instead",
            lobby.local_ports.len()
        );

        match lobby.port_player_map.get(&PlayerControllerPort::One) {
            Some(player_option) => {
                assert!(
                    player_option.is_some(),
                    "expected player to be in port one but was not"
                );
                if let Some(player) = player_option {
                    assert!(
                        player.player_connection_id.is_some(),
                        "expected player connection id to be set but was none instead"
                    );
                }
            }
            None => {
                panic!("expected to find port 1 in hash map keys but was not found");
            }
        }
    }

    #[test]
    fn password_spawns_empty_and_sets_successfully() {
        let mut lobby = ServerResource::default();
        assert!(lobby.lobby_password.is_none());
        lobby.update_password("test string");
        if let Some(password) = lobby.lobby_password {
            assert_eq!(password, "test string");
        }
    }


      //TODO: need to add the following unit tests

    //adding player to full lobby

    //adding player to uninitialized player list

    //disconnecting player with ID not in player list

    //disconnecting player with ID in player list

    //disconnecting player by port

    // trying to initialize_port_mapping when already initialized returns in no error and also ends
    // early without re-setting everything
}
