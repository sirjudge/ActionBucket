use bevy::prelude::*;

#[derive(Debug, Default, States, Eq, PartialEq, Hash, Clone)]
pub enum InputType {
    #[default]
    Keyboard,
    Controller,
}
