use bevy::input::gamepad::Gamepad;

pub mod input;
pub mod input_type;
pub mod controller_port;

//TODO: Need to add unit test for this
/// Returns the usb ID of the controller
/// in theory this should maybe be unique enough? I'm not entirely sure if
/// two of the same controller has the same ID. Bevy lists these as "usb id". This can be easily
/// changed later to extract a more unique ID later now
pub fn get_controller_id(gamepad: &Gamepad) -> Result<String, &str> {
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
