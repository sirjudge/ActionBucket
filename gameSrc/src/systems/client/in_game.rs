use crate::{
    game::{
        fighter::Fighter, fighter_actions::FighterAction, fighter_data_loader::get_fighter_list,
        state::GameState,
    },
    infra::{constants::BASE_PLAYER_SPEED, rngeesus},
    systems::{
        inputs::{
            controller_port::PlayerControllerPort, get_controller_id, input::LocalInputResource,
        },
        server::{server_resource::ServerResource, server_state::ServerState},
    },
};
use bevy::prelude::*;
use bevy::{math::ops::abs, platform::collections::HashMap};
use std::collections::VecDeque;

const AXIS_DEADZONE: f32 = 0.05;

#[derive(Component)]
pub struct InGamePlugin;

#[derive(Component)]
pub struct InGameUi;

#[derive(Resource, Default)]
pub struct FightResource {
    fighter_list: HashMap<i16, Fighter>,
    spawn_queue: VecDeque<(PlayerControllerPort, Fighter)>,
}

impl FightResource {
    fn get_random_fighter_from_list(&self) -> Fighter {
        if self.fighter_list.is_empty() {
            panic!("Error spawning fighter's fighter list is empty");
        }

        let random_id = rngeesus::generate_rand_i16(1, 4);
        match self.fighter_list.get(&random_id) {
            Some(fighter) => fighter.clone(),
            None => {
                panic!("Could not find chosen fighter in fighter list")
            }
        }
    }
}

#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
pub enum MatchState {
    #[default]
    Uninitialized,
    Initializing,
    InProgress,
    Completed,
}

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<InputMessage>();

        app.insert_resource(FightResource {
            ..Default::default()
        })
        .insert_state(MatchState::Uninitialized);

        app.add_systems(Update, Self::state_update);
        
        app.add_systems(
            Update,
            (Self::spawn_queue, Self::input_reader, Self::input_message_reader)
            .chain()
            .run_if(in_state(GameState::InMatch)),
        );
       
        app.add_systems(Update, Self::input_message_reader);
    }
}

#[derive(Message, Debug)]
pub struct InputMessage {
    pub fighter_action: FighterAction,
    pub controller_id: String,
    pub player_port: PlayerControllerPort,
    pub movement: Option<Vec2>,
}

impl InGamePlugin {
    fn input_message_reader(
        mut fighters: Query<(&PlayerControllerPort, &Fighter, &mut Transform)>,
        mut input_message_reader: MessageReader<InputMessage>,
        time: Res<Time>
    ) {
        for message in input_message_reader.read() {
            // let time_delta = time.delta_secs();
            info!("Received input message:{:?}", message);
            let Some((_, fighter, mut transform)) = fighters
                .iter_mut()
                .find(|(port, _, _)| **port == message.player_port)
            else {
                warn!("No fighter spawned for port {:?}", message.player_port);
                continue;
            };

            match message.fighter_action {
                FighterAction::Movement => {
                    if let Some(dir) = message.movement {
                        let speed =
                            BASE_PLAYER_SPEED * fighter.fighter_stats.base_speed_multiplier as f32;
                        transform.translation += (dir * speed * time.delta_secs()).extend(0.0);
                    }
                }
                other => debug!("Unhandled action {:?} for {:?}", other, message.player_port),
            }
        }
    }

    fn local_controller_input(
        gamepad: &Gamepad,
        controller_id: String,
        player_port: PlayerControllerPort,
        message_writer: &mut MessageWriter<InputMessage>,
    ) {
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::North) {
            message_writer.write(InputMessage {
                fighter_action: FighterAction::Taunt,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::East) {
            info!("east special attack button pressed");
            message_writer.write(InputMessage {
                fighter_action: FighterAction::SpecialAttack,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::South) {
            message_writer.write(InputMessage {
                fighter_action: FighterAction::Jump,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::West) {
            message_writer.write(InputMessage {
                fighter_action: FighterAction::NormalAttack,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger) {
            info!("left trigger grab pressed");
            message_writer.write(InputMessage {
                fighter_action: FighterAction::Grab,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger) {
            info!("right trigger grab right presed");
            message_writer.write(InputMessage {
                fighter_action: FighterAction::Grab,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger2) {
            info!("left trigger 2 doge");
            message_writer.write(InputMessage {
                fighter_action: FighterAction::RollLeft,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: None,
            });
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger2) {
            info!("right trigger 2 dodge");
            message_writer.write(InputMessage {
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
            message_writer.write(InputMessage {
                fighter_action: FighterAction::Movement,
                controller_id: controller_id.clone(),
                player_port: player_port.clone(),
                movement: Some(left_stick.clamp_length_max(1.0)),
            });
        }

        let left_stick = gamepad.left_stick();
        if let Some(right_x) = gamepad.get(GamepadAxis::RightStickX)
            && abs(right_x) > AXIS_DEADZONE
        {
            info!("Right stick X: {right_x}");
        }
        if let Some(right_y) = gamepad.get(GamepadAxis::RightStickY)
            && abs(right_y) > AXIS_DEADZONE
        {
            info!("Right stick Y: {right_y}");
        }
    }
    fn input_reader(
        gamepads: Query<(&Name, &Gamepad)>,
        local_input_resource: Res<LocalInputResource>,
        server_state: Res<State<ServerState>>,
        mut input_message_writer: MessageWriter<InputMessage>,
    ) {
        for (name, gamepad) in gamepads.iter() {
            match get_controller_id(gamepad) {
                Ok(controller_id) => {
                    if server_state.get() == &ServerState::Started {
                        if let Some(local_port) = local_input_resource
                            .controller_to_port_map
                            .get(&controller_id)
                        {
                            Self::local_controller_input(
                                gamepad,
                                controller_id,
                                local_port.clone(),
                                &mut input_message_writer,
                            );
                        } else {
                            error!(
                                "could not handle input from name:{name} controllerId:{controller_id}"
                            );
                        }
                    } else {
                        todo!("controlling players when not self hosting not currently supported");
                    }
                }
                Err(error) => error!(
                    "Could not get controller id when registering input:{:?}",
                    error
                ),
            }
        }
    }

    //TODO: this isn't working as I'd hope because of borrow checker which is okay and not okay
    // Translates controller input to client actions
    // fn input_reader_with_gamepad_parallel(
    //     gamepads: Query<(&Name, &Gamepad)>,
    //     local_input_resource: Res<LocalInputResource>,
    //     local_lobby: Res<LocalLobbyConfiguration>,
    //     server_state: Res<State<ServerState>>,
    //     mut input_message_writer: MessageWriter<InputMessage>,
    // ) {
    //     gamepads
    //         .par_iter()
    //         .for_each(|(name, gamepad)| match get_controller_id(gamepad) {
    //             Ok(controller_id) => {
    //                 if server_state.get().eq(&ServerState::Started) {
    //                     if let Some(local_port) = local_input_resource
    //                         .controller_to_port_map
    //                             .get(&controller_id)
    //                     {
    //                         Self::local_controller_input(gamepad, controller_id, local_port.clone(), input_message_writer);
    //                     } else {
    //                         error!("could not handle input from name:{name} controllerId:{controller_id}");
    //                     }
    //                 } else {
    //                     todo!("controlling players when not self hosting not currently supported");
    //                 }
    //             }
    //             Err(error) => {
    //                 error!(
    //                     "Could not get controller id when registering input:{:?}",
    //                     error
    //                 );
    //             }
    //         });
    // }

    fn spawn_queue(
        mut fight_resource: ResMut<FightResource>,
        commands: Commands,
        asset_server: Res<AssetServer>,
        window: Single<&Window>,
    ) {
        if let Some((port, fighter)) = fight_resource.spawn_queue.pop_front() {
            Self::spawn_fighter(fighter, commands, asset_server, window, port);
        }
    }

    fn spawn_fighter(
        fighter: Fighter,
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        window: Single<&Window>,
        player_controller_port: PlayerControllerPort,
    ) {
        //TODO: Need to add sprite loading from the input data with sprite path + copy the sprites over
        // let bucket_sprite = match rngeesus::generate_rand_i8(1, 2) {
        //     1 => Sprite::from_image(asset_server.load("sprites/bucket_1.png")),
        //     2 => Sprite::from_image(asset_server.load("sprites/bucket_2.png")),
        //     _ => {
        //         //TODO: Should change this to load some kind of "sprite not found" bucket
        //         error!("could not load sprite so defaulting to sprite 1");
        //         Sprite::from_image(asset_server.load("sprites/bucket_1.png"))
        //     }
        // };

        let spawn_coords = Self::generate_spawn_coords(window);
        commands.spawn((
            Node {
                ..Default::default()
            },
            Sprite::from_image(asset_server.load(fighter.fighter_stats.sprite_path.clone())),
            fighter,
            player_controller_port,
            Transform::from_xyz(spawn_coords.x, spawn_coords.y, spawn_coords.z),
        ));
    }

    fn generate_spawn_coords(window: Single<&Window>) -> Vec3 {
        let x_max = window.resolution.width() / 4.0;
        let x_min = -x_max;
        let y_max = window.resolution.height() / 4.0;
        let y_min = -y_max;

        let rand_x = rand::random_range(x_min..x_max);
        let rand_y = rand::random_range(y_min..y_max);

        debug!("x_max:{:?} x_min {:?}", x_max, x_min);
        debug!("y_max:{:?} y_max: {:?}", y_max, y_min);
        debug!("Spawning fighter at ({:?},{:?})", rand_x, rand_y);
        vec3(rand_x, rand_y, 0.0)
    }

    fn state_update(
        game_state: Res<State<GameState>>,
        mut next_game_state: ResMut<NextState<GameState>>,
        match_state: Res<State<MatchState>>,
        mut next_match_state: ResMut<NextState<MatchState>>,
        fight_resource: ResMut<FightResource>,
        lobby: ResMut<ServerResource>,
    ) {
        match game_state.get() {
            &GameState::MatchStarting => {
                //TODO: Initialize and do match starting things
                match match_state.get() {
                    MatchState::Uninitialized => {
                        //initialize
                        info!("starting match initialization");
                        Self::initialize_match(fight_resource, lobby);

                        info!("completed match initialization, updating game states");
                        next_game_state.set(GameState::InMatch);
                        next_match_state.set(MatchState::InProgress);
                        info!(
                            "updated game and match state to GameState::InMatch and MatchState::InProgress"
                        );
                    }
                    _ => {
                        // Do Nothing
                    }
                }
            }
            _ => {
                // Do Nothing
            }
        }
    }

    /// Initializes the Fight resource and spawns in currently added player's in the port mapping
    /// along with their given fighter
    fn initialize_match(mut fight_resource: ResMut<FightResource>, lobby: ResMut<ServerResource>) {
        //Initialize fighter list for which to spawn fighters in from
        if fight_resource.fighter_list.is_empty() {
            fight_resource.fighter_list = get_fighter_list();
        }

        // initialize and spawn in each player's fighters
        for (port, player_option) in lobby.port_player_map.iter() {
            let Some(player) = player_option else {
                continue;
            };

            match player.selected_fighter.clone() {
                None => {
                    panic!(
                        "Player currently loaded in has no selected fighter:{:?}, defaulting to random instead",
                        player
                    );

                    //NOTE: In this case I want to hard crash if we don't have a player set instead
                    //of randomizing. I think we need to have a character at this point
                    // let random_fighter = fight_resource.get_random_fighter_from_list();
                    // let _ = player.selected_fighter.insert(random_fighter);
                }
                Some(fighter) => {
                    info!(
                        "spawning player:{:?} with selected fighter of :{:?}",
                        player, fighter
                    );

                    fight_resource
                        .spawn_queue
                        .push_back((port.clone(), fighter));
                }
            }
        }
    }
}
