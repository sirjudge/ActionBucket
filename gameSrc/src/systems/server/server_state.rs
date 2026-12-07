use bevy::prelude::*;

pub enum ConnectionAction {
    Connect,
    Disconnect,
}

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ServerState {
    Starting,
    Started,
    Stopped,
    Stopping,
}
