use bevy::prelude::*;

use crate::systems::inputs::{controller_port::PlayerControllerPort, input::LocalInputResource};

#[derive(Component)]
struct Cursor;

#[derive(Component)]
pub struct CursorPlugin;

impl Plugin for CursorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                Self::spawn_cursor_from_controller_event,
                Self::despawn_unconnected_controller,
            ),
        );
    }
}

//TODO: Need to do some  additional testing on the input resource's `is_changed()` method to
//determine if that's working as intended. Might want to change that to read from the controller
//connection event firing bevy provides
impl CursorPlugin {
    fn spawn_cursor_from_controller_event(
        local_input_resource: Res<LocalInputResource>,
        mut commands: Commands,
        cursor_query: Query<&PlayerControllerPort, With<Cursor>>,
        mut asset_server: Res<AssetServer>,
    ) {
        // bail early if the input resource hasn't changed
        if !local_input_resource.is_changed() {
            debug!("local input hasn't changed in spawn cursor from controllers mapped");
            return;
        }

        // bail early if we haven't mapped any controllers
        if local_input_resource.controller_to_port_map.is_empty() {
            debug!("no local inputs mapped, bailing early");
            return;
        }

        // loop over ports
        // if we match the connected port we've already spawned and bail early
        // else spawn a new cursor with the connected port
        match Self::get_ports_by_query(cursor_query) {
            Ok(port_list) => {
                for port in port_list {
                    for (_, connected_port) in local_input_resource.controller_to_port_map.iter() {
                        if port.eq(connected_port) {
                            return;
                        }


                        let port_icon = match port {
                            PlayerControllerPort::One => "port1.png", 
                            PlayerControllerPort::Two => "port2.png",
                            PlayerControllerPort::Three => "port3.png",
                            PlayerControllerPort::Four => "port4.png",
                            PlayerControllerPort::Five => "port5.png",
                            PlayerControllerPort::Six => "port6.png",
                            PlayerControllerPort::Seven => "port7.png",
                            PlayerControllerPort::Eight => "port8.png",
                            PlayerControllerPort::Nine => "port9.png",
                            PlayerControllerPort::Ten => "port10.png",
                            PlayerControllerPort::Eleven => "port11.png",
                            PlayerControllerPort::Twelve => "port12.png",
                            PlayerControllerPort::Thirteen => "port13.png",
                            PlayerControllerPort::Fourteen => "port14.png",
                            PlayerControllerPort::Fifteen => "port15.png",
                            PlayerControllerPort::Sixteen => "port16.png",
                        };
                        commands.spawn((
                            Node { 
                                flex_direction: FlexDirection::Row,
                                ..default()
                            },
                            Cursor,
                            connected_port.clone(),
                            Sprite::from_image(asset_server.load("sprites/cursor.png")),
                            children![
                                (
                                    Node {
                                        width: px(100),
                                        height: px(100),
                                        ..default()
                                    },
                                    Sprite::from_image(asset_server.load("sprites/port_icon/"))
                                )
                            ],
                        ));
                    }
                }
            }
            Err(error) => {
                error!("Error occurred when getting ports:{}", error);
            }
        };
    }

    fn get_ports_by_query(
        cursor_query: Query<&PlayerControllerPort, With<Cursor>>,
    ) -> Result<Vec<PlayerControllerPort>, String> {
        if cursor_query.is_empty() {
            return Err("cursor query is empty so no ports could be retrieved".to_string());
        }

        let mut output_vec = Vec::new();
        for port in cursor_query.iter() {
            output_vec.push(port.clone());
        }

        Ok(output_vec)
    }

    /// reads from the `LocalInputResource` managed by the `InputPlugin` to despawn any controller cursors
    /// that are currently spawned that have no controller associated
    fn despawn_unconnected_controller(
        local_input_resource: Res<LocalInputResource>,
        mut commands: Commands,
        mut spawned_cursor_query: Query<&Cursor>,
    ) {
        if local_input_resource.is_changed() {
            debug!("Local input resource unchanged in despawn controller bailing early");
            return;
        }

        if spawned_cursor_query.is_empty() {
            warn!("No cursors detected from cursor query");
            return;
        }
    }
}
