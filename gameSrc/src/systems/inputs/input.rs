use std::collections::VecDeque;

use crate::{
    game::{fighter_actions::FighterAction, state::GameState},
    infra::constants::AXIS_DEADZONE,
    systems::{
        client::{
            cursor::{CursorAction, CursorInputMessage},
            in_game::InGameInputMessage,
        },
        inputs::{controller_port::PlayerControllerPort, get_controller_id},
    },
};
use bevy::{platform::collections::HashMap, prelude::*};
use strum::IntoEnumIterator;

#[derive(Resource)]
pub struct LocalInputResource {
    pub controller_to_port_map: HashMap<String, PlayerControllerPort>,
    pub connected_player_ports: VecDeque<PlayerControllerPort>,
}

impl Default for LocalInputResource {
    fn default() -> Self {
        LocalInputResource {
            controller_to_port_map: HashMap::new(),
            connected_player_ports: VecDeque::new(),
        }
    }
}

#[derive(Component)]
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(LocalInputResource::default());
        app.add_systems(
            Update,
            (Self::detect_connected_gamepads, Self::input_reader),
        );
    }
}

/// Responsible for registering device inputs and creating a basis for handling 1 or more
/// controllers on the same device.
/// Note: this is a good starting point to look at for further development as the bevy docs go a
/// little light here
/// https://bevy-cheatbook.github.io/input/gamepad.html
impl InputPlugin {
    fn detect_connected_gamepads(
        gamepads: Query<(&Name, &Gamepad)>,
        mut local_input_resource: ResMut<LocalInputResource>,
    ) {
        if gamepads.is_empty() {
            warn!("no gamepads detected, bailing early");
            return;
        }

        for (_, gamepad) in &gamepads {
            match get_controller_id(gamepad) {
                Ok(controller_id) => {
                    match local_input_resource
                        .controller_to_port_map
                        .get(&controller_id)
                    {
                        Some(_) => {
                            // if we already have the controller mapped do nothing
                        }
                        None => {
                            warn!("Port not already assigned to ID");
                            match Self::get_available_local_port(&local_input_resource) {
                                Ok(local_port) => {
                                    match Self::register_new_input(
                                        local_port,
                                        controller_id.clone(),
                                        &mut local_input_resource,
                                    ) {
                                        Ok(_) => {
                                            info!(
                                                "Successfully registered local input:{:?}",
                                                controller_id
                                            )
                                        }
                                        Err(error) => {
                                            error!(
                                                "Could not complete controller registration:{:?}",
                                                error
                                            );
                                        }
                                    }
                                }
                                Err(error) => {
                                    error!("could not find available open local port:{:?}", error);
                                }
                            }
                        }
                    }
                }
                Err(error) => {
                    panic!("could not find controller id from gamepad:{:?}", error);
                }
            }
        }
    }

    fn register_new_input(
        player_port: PlayerControllerPort,
        controller_id: String,
        local_resource: &mut LocalInputResource,
    ) -> Result<(), &str> {
        if local_resource.connected_player_ports.contains(&player_port) {
            return Err("cannot add a player to an already connected port");
        }

        local_resource
            .connected_player_ports
            .push_back(player_port.clone());

        if local_resource
            .controller_to_port_map
            .contains_key(&controller_id)
        {
            return Err("cannot add a controller id that's already connected");
        }
        local_resource
            .controller_to_port_map
            .insert(controller_id, player_port.clone());
        Ok(())
    }

    fn get_available_local_port(
        local_resource: &LocalInputResource,
    ) -> Result<PlayerControllerPort, String> {
        if local_resource.controller_to_port_map.is_empty() {
            return Ok(PlayerControllerPort::One);
        }

        for port in PlayerControllerPort::iter() {
            if !local_resource.connected_player_ports.contains(&port) {
                return Ok(port);
            }
        }

        Err("No available ports found".to_string())
    }

    fn in_game_input(
        gamepad: &Gamepad,
        controller_id: String,
        player_port: PlayerControllerPort,
        message_writer: &mut MessageWriter<InGameInputMessage>,
    ) {
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::North) {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Taunt,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::East) {
            info!("east special attack button pressed");
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::SpecialAttack,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::South) {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Jump,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::West) {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::NormalAttack,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger) {
            info!("left trigger grab pressed");
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Grab,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger) {
            info!("right trigger grab right presed");
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Grab,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger2) {
            info!("left trigger 2 doge");
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::RollLeft,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger2) {
            info!("right trigger 2 dodge");
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::RollRight,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::Start) {
            info!("start button");
            //TODO: Pause here
        }
        if gamepad.just_pressed(GamepadButton::Select) {
            info!("select button");
            //TODO: do nothing in game? Not sure what select should really even do
        }
        if gamepad.just_pressed(GamepadButton::LeftThumb) {
            info!("left thumb button");
        }
        if gamepad.just_pressed(GamepadButton::RightThumb) {
            info!("right thumb button");
        }

        let left_stick = gamepad.left_stick();
        if left_stick.length() > AXIS_DEADZONE {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Movement,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: Some(left_stick.clamp_length_max(1.0)),
            });
        } else {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::Movement,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }

        let right_stick = gamepad.right_stick();
        if right_stick.length() > AXIS_DEADZONE {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::RightStick,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: Some(right_stick.clamp_length_max(1.0)),
            });
        } else {
            message_writer.write(InGameInputMessage {
                fighter_action: FighterAction::RightStick,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
    }

    fn menu_input(
        gamepad: &Gamepad,
        controller_id: String,
        player_port: PlayerControllerPort,
        message_writer: &mut MessageWriter<CursorInputMessage>,
    ) {
        let left_stick = gamepad.left_stick();
        if left_stick.length() > AXIS_DEADZONE {
            message_writer.write(CursorInputMessage {
                movement: Some(left_stick.clamp_length_max(1.0)),
                cursor_action: CursorAction::Move,
                player_port: player_port.clone(),
            });
        }

        if gamepad.just_pressed(GamepadButton::South) {
            message_writer.write(CursorInputMessage {
                movement: Some(left_stick.clamp_length_max(1.0)),
                cursor_action: CursorAction::Accept,
                player_port: player_port.clone(),
            });
        }
    }

    fn input_reader(
        gamepads: Query<(&Name, &Gamepad)>,
        local_input_resource: Res<LocalInputResource>,
        mut in_game_input_message_writer: MessageWriter<InGameInputMessage>,
        mut menu_input_message_writer: MessageWriter<CursorInputMessage>,
        system_state: Res<State<GameState>>,
    ) {
        for (name, gamepad) in gamepads.iter() {
            match get_controller_id(gamepad) {
                Ok(controller_id) => {
                    if let Some(local_port) = local_input_resource
                        .controller_to_port_map
                        .get(&controller_id)
                    {
                        match **system_state {
                            GameState::Initializing => {
                                // DO NOTHING
                            }
                            GameState::Initialized => {
                                //DO NOTHING
                            }
                            GameState::Menu => {
                                Self::menu_input(
                                    gamepad,
                                    controller_id,
                                    local_port.clone(),
                                    &mut menu_input_message_writer,
                                );
                            }
                            GameState::Paused => {
                                // DO NOTHING
                            }
                            GameState::Loading => {
                                // DO NOTHING
                            }
                            GameState::GameOver => {
                                // DO NOTHING
                            }
                            GameState::MatchStarting => {
                                // DO NOTHING
                            }
                            GameState::InMatch => {
                                Self::in_game_input(
                                    gamepad,
                                    controller_id,
                                    local_port.clone(),
                                    &mut in_game_input_message_writer,
                                );
                            }
                        }
                    } else {
                        error!(
                            "could not handle input from name:{name} controllerId:{controller_id}"
                        );
                    }
                }
                Err(error) => error!(
                    "Could not get controller id when registering input:{:?}",
                    error
                ),
            }
        }
    }
}

#[cfg(test)]
mod input_plugin_tests {
    // Note: if we just make sure we've got good enough looking data returning
    // I consider this a good test. mocking or faking connected devices at doesn't seem
    // as helpful as just looking at live data but cuold be expanded later if more grainular
    // tests are required
    #[test]
    fn get_input_devices_returns_one_or_more_devices() {}
}
