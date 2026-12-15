use crate::systems::inputs::{controller_port::PlayerControllerPort, input::LocalInputResource};
use bevy::prelude::*;

pub const CURSOR_SPEED: f32 = 100.0;

#[derive(Debug)]
pub enum CursorAction {
    Accept,
    Move,
}

#[derive(Message, Debug)]
pub struct CursorInputMessage {
    pub movement: Option<Vec2>,
    pub cursor_action: CursorAction,
    pub player_port: PlayerControllerPort,
}

#[derive(Component)]
pub struct Cursor;

#[derive(Component)]
pub struct CursorPlugin;

impl Plugin for CursorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CursorInputMessage>();
        app.add_systems(
            Update,
            (
                Self::spawn_cursor_from_controller_event,
                Self::despawn_unconnected_controller,
                Self::cursor_input,
            ),
        );
    }
}

//TODO: Need to do some  additional testing on the input resource's `is_changed()` method to
//determine if that's working as intended. Might want to change that to read from the controller
//connection event firing bevy provides
impl CursorPlugin {
    fn cursor_input(
        mut cursor_input_message_reader: MessageReader<CursorInputMessage>,
        mut cursor_query: Query<(&PlayerControllerPort, &mut Transform), With<Cursor>>,
        time: Res<Time>,
    ) {
        for message in cursor_input_message_reader.read() {
            let Some((player_port, mut cursor_transform)) = cursor_query
                .iter_mut()
                .find(|(port, _)| **port == message.player_port)
            else {
                error!(
                    "did not find a cursor attached to port:{:?} for cursor input {:?}",
                    message.player_port, message.cursor_action
                );
                return;
            };

            match message.cursor_action {
                CursorAction::Accept => {
                    info!(
                        "registered accept action from port:{:?}",
                        message.player_port
                    );
                    todo!("accept action in cursor input is not yet implemented");
                }
                CursorAction::Move => match message.movement {
                    Some(movement_vector) => {
                        cursor_transform.translation +=
                            (movement_vector * CURSOR_SPEED * time.delta_secs()).extend(0.0);
                    }
                    None => {
                        error!(
                            "cursor action is movement but no movement vector was sent for cursor input"
                        );
                        return;
                    }
                },
            }
        }
    }

    fn spawn_cursor_from_controller_event(
        local_input_resource: Res<LocalInputResource>,
        mut commands: Commands,
        cursor_query: Query<&PlayerControllerPort, With<Cursor>>,
        asset_server: Res<AssetServer>,
    ) {
        // bail early if the input resource hasn't changed
        // if !local_input_resource.is_changed() {
        //     debug!("local input hasn't changed in spawn cursor from controllers mapped");
        //     return;
        // }
        //
        // bail early if we haven't mapped any controllers
        if local_input_resource.controller_to_port_map.is_empty() {
            debug!("no local inputs mapped, bailing early");
            return;
        }

        // loop over ports
        // if we match the connected port we've already spawned and bail early
        // else spawn a new cursor with the connected port
        for (_, connected_port) in local_input_resource.controller_to_port_map.iter() {
            for port in cursor_query {
                if port.eq(connected_port){
                    // already spawned
                    continue; 
                }
            }
            commands.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
                Cursor,
                Sprite::from_image(asset_server.load("sprites/cursor.png")),
                connected_port.clone(),
                children![(
                    Node {
                        width: px(100),
                        height: px(100),
                        ..default()
                    },
                    Self::get_port_icon_path_from_port(connected_port, &asset_server)
                )],
            ));
        }
    }

    fn get_port_icon_path_from_port(
        port: &PlayerControllerPort,
        asset_server: &AssetServer,
    ) -> Sprite {
        let port_icon_path = match port {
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

        let port_path = format!("sprites/port_icon/{port_icon_path}");
        Sprite::from_image(asset_server.load(port_path))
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
        mut spawned_cursor_query: Query<(Entity, &PlayerControllerPort), With<Cursor>>,
    ) {
        // if local_input_resource.is_changed() {
        //     debug!("Local input resource unchanged in despawn controller bailing early");
        //     return;
        // }

        if spawned_cursor_query.is_empty() {
            warn!("No cursors detected from cursor query");
            return;
        }

        for (cursor_entity, cursor_port) in spawned_cursor_query {
            let mut match_found = false;
            for port in &local_input_resource.connected_player_ports {
                if port.eq(cursor_port) {
                    match_found = true;
                    break;
                }
            }

            // if we don't have a controller match then we want to despawn 
            // the cursor with the port associated else move to the newt cursor 

            if match_found {
                // Do nothing
            }
            else {
                // despawn the current cursor entity
                commands.entity(cursor_entity).despawn();
            }
            
        }
    }
}
