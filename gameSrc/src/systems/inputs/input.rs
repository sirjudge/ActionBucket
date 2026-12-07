use bevy::{
    // TODO: Want to come back and take a closer look at these
    // input::gamepad::{GamepadEvent, gamepad_connection_system},
    prelude::*,
};

#[derive(Resource)]
pub struct LocalInputResource;

impl Default for LocalInputResource {
    fn default() -> Self {
        LocalInputResource
    }
}

#[derive(Component)]
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(LocalInputResource::default());
        // app.add_systems(Update, gamepad_event_processing_system)
        app.add_systems(Update, Self::debug_connected_gamepads);
    }
}

/// Responsible for registering device inputs and creating a basis for handling 1 or more
/// controllers on the same device.
/// Note: this is a good starting point to look at for further development as the bevy docs go a
/// little light here
/// https://bevy-cheatbook.github.io/input/gamepad.html
impl InputPlugin {
    fn debug_connected_gamepads(gamepads: Query<(&Name, &Gamepad)>) {
        for (name, gamepad) in &gamepads {
            println!("{name}");

            if gamepad.just_pressed(GamepadButton::North) {
                println!("{} just pressed North", name)
            }

            if let Some(left_stick_x) = gamepad.get(GamepadAxis::LeftStickX) {
                println!("left stick X: {}", left_stick_x)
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
