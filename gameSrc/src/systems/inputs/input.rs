use std::collections::VecDeque;

use crate::{game::state::GameState, systems::{
    inputs::controller_port::PlayerControllerPort, server::server_resource::ServerResource,
}};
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
        app.add_systems(Update, Self::detect_connected_gamepads);
        app.add_systems(Update,Self::controller_to_server_input_handler.run_if(in_state(GameState::InMatch)));
    }
}

//TODO: Need to add unit test for this
/// Returns the usb ID of the controller
/// in theory this should maybe be unique enough? I'm not entirely sure if
/// two of the same controller has the same ID. Bevy lists these as "usb id". This can be easily
/// changed later to extract a more unique ID later now
fn get_controller_id(gamepad: &Gamepad) -> Result<String, &str> {
    let mut return_string = String::default();
    if let Some(vendor_id) = gamepad.vendor_id() {
        let vendor_string = vendor_id.to_string();
        return_string.push_str(&vendor_string);
    } else {
        return Err("could not find gamepad vendor_id");
    }

    match gamepad.product_id() {
        Some(proudct_id) => {
            return_string.push_str(&proudct_id.to_string());
        }
        None => {
            return Err("could not find gamepad vendor_id");
        }
    }

    if return_string.is_empty() {
        return Err("Found controller but could could handle it");
    }

    Ok(return_string.clone())
}

/// Responsible for registering device inputs and creating a basis for handling 1 or more
/// controllers on the same device.
/// Note: this is a good starting point to look at for further development as the bevy docs go a
/// little light here
/// https://bevy-cheatbook.github.io/input/gamepad.html
impl InputPlugin {

    fn controller_to_server_input_handler(){
        //TODO: handle translation of controller input to the sprites on the screen + sync that to
        //the server
    }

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
