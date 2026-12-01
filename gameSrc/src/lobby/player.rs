use crate::game::fighter::Fighter;
use bevy::{asset::uuid::Uuid, log::error, state::state::States};
use std::fmt::Display;
use strum_macros::EnumIter;

#[derive(Default, Clone, Debug, Eq, PartialEq)]
pub enum PlayerConnectionType {
    #[default]
    Unconnected,
    Local,
    Remote,
    Host,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlayerType {
    Human,
    CPU,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub selected_fighter: Option<Fighter>,
    pub player_connection_type: PlayerConnectionType,
    pub player_connection_id: Option<Uuid>,
    pub player_type: PlayerType,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            selected_fighter: Default::default(),
            player_connection_type: PlayerConnectionType::Unconnected, 
            player_connection_id:None, 
            //TODO: Not sure what the best way to handle this
            //default is. Keep human for now and expand to cpu later maybe?
            player_type: PlayerType::Human,
        }
    }
}

//TODO: Should come back and re-evaluate this later
impl PartialEq for Player {
    fn eq(&self, other: &Self) -> bool {
        (self.player_connection_id == other.player_connection_id)
            && (self.player_connection_type == other.player_connection_type)
    }
}

// Eq is a marker trait. The empty body asserts that the custom
// PartialEq logic is reflexive, symmetric, and transitive.
impl Eq for Player {}

impl Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let connection_string = match self.player_connection_type {
            PlayerConnectionType::Unconnected => "Unconnected Player".to_string(),
            PlayerConnectionType::Local => "Connected locally".to_string(),
            PlayerConnectionType::Remote => "Connected Remote".to_string(),
            PlayerConnectionType::Host => "Hosting Lobby".to_string(),
        };

        let fighter_string = match self.selected_fighter {
            Some(fighter) => {
                format!("Fighter id:{:?}", fighter.fighter_stats.character_id).to_string()
            }
            None => "No fighter selected".to_string(),
        };

        write!(f, "{},{}", connection_string, fighter_string)
    }
}

#[cfg(test)]
mod player_tests {
    use super::*;

    #[test]
    fn default_player_initializes(){
        let default_player = Player::default();
        assert!(default_player.selected_fighter.is_none());
        assert_eq!(default_player.player_connection_type, PlayerConnectionType::Unconnected);
        assert!(default_player.player_connection_id.is_none());
    }
}
