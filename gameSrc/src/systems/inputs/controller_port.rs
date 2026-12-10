use bevy::{ecs::component::Component, log::error, state::state::States};
use strum_macros::EnumIter;

#[derive(Component,Debug, Default, States, Eq, PartialEq, Hash, Clone, EnumIter)]
#[repr(i8)]
pub enum PlayerControllerPort {
    #[default]
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Eleven = 11,
    Twelve = 12,
    Thirteen = 13,
    Fourteen = 14,
    Fifteen = 15,
    Sixteen = 16,
}

impl PlayerControllerPort {
    pub fn i8_to_port(port_number: &i8) -> Result<PlayerControllerPort, &str> {
        if *port_number <= 0 {
            let return_string = stringify!(
                "Could not parse port number less than or equal to 0:{}",
                port_number.clone()
            );
            error!(return_string);
            return Err(return_string);
        }
        match port_number {
            1 => Ok(PlayerControllerPort::One),
            2 => Ok(PlayerControllerPort::Two),
            3 => Ok(PlayerControllerPort::Three),
            4 => Ok(PlayerControllerPort::Four),
            5 => Ok(PlayerControllerPort::Five),
            6 => Ok(PlayerControllerPort::Six),
            7 => Ok(PlayerControllerPort::Seven),
            8 => Ok(PlayerControllerPort::Eight),
            9 => Ok(PlayerControllerPort::Nine),
            10 => Ok(PlayerControllerPort::Ten),
            11 => Ok(PlayerControllerPort::Eleven),
            12 => Ok(PlayerControllerPort::Twelve),
            13 => Ok(PlayerControllerPort::Thirteen),
            14 => Ok(PlayerControllerPort::Fourteen),
            15 => Ok(PlayerControllerPort::Fifteen),
            16 => Ok(PlayerControllerPort::Sixteen),
            _ => Err(stringify!(
                "Player Port numbers above 16 aren't allowed:{:?}",
                port_number
            )),
        }
    }
}

