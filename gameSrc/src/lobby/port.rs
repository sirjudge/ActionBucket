use bevy::{log::error, state::state::States};
use strum_macros::EnumIter;

#[derive(Debug, Default, States, Eq, PartialEq, Hash, Clone, EnumIter)]
#[repr(i8)]
pub enum PlayerPort {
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

impl PlayerPort {
    pub fn i8_to_port(port_number: &i8) -> Result<PlayerPort, &str> {
        if *port_number <= 0 {
            let return_string = stringify!(
                "Could not parse port number less than or equal to 0:{}",
                port_number.clone()
            );
            error!(return_string);
            return Err(return_string);
        }
        match port_number {
            1 => Ok(PlayerPort::One),
            2 => Ok(PlayerPort::Two),
            3 => Ok(PlayerPort::Three),
            4 => Ok(PlayerPort::Four),
            5 => Ok(PlayerPort::Five),
            6 => Ok(PlayerPort::Six),
            7 => Ok(PlayerPort::Seven),
            8 => Ok(PlayerPort::Eight),
            9 => Ok(PlayerPort::Nine),
            10 => Ok(PlayerPort::Ten),
            11 => Ok(PlayerPort::Eleven),
            12 => Ok(PlayerPort::Twelve),
            13 => Ok(PlayerPort::Thirteen),
            14 => Ok(PlayerPort::Fourteen),
            15 => Ok(PlayerPort::Fifteen),
            16 => Ok(PlayerPort::Sixteen),
            _ => Err(stringify!(
                "Player Port numbers above 16 aren't allowed:{:?}",
                port_number
            )),
        }
    }
}

