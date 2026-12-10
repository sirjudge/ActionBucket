use crate::{
    game::{fighter::Fighter, fighter_data_loader::get_fighter_list, state::GameState},
    infra::rngeesus,
    systems::{
        client::lobby_client::LocalLobbyConfiguration,
        inputs::{
            controller_port::PlayerControllerPort, get_controller_id, input::LocalInputResource,
        },
        server::{server_resource::ServerResource, server_state::ServerState},
    },
};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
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
        app.insert_resource(FightResource {
            ..Default::default()
        })
        .insert_state(MatchState::Uninitialized);

        app.add_systems(Update, Self::state_update);
        app.add_systems(
            Update,
            (Self::spawn_queue, Self::input_handler).run_if(in_state(GameState::InMatch)),
        );
    }
}

impl InGamePlugin {
    /// if server is self hosted we can get away with saving network cycles by directly interacting
    /// with the screen and resources
    /// bad separation of concern but go faster
    fn handle_local_input() {
        todo!("need to handle local input in in_game.rs");
    }

    fn local_controller_input(
        gamepad: &Gamepad,
        controller_id: String,
        player_port: PlayerControllerPort,
    ) {
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::North) {
            info!("north button pushed");
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::East) {
            info!("east special attack button pressed");
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::South) {
            info!("south jump button pressed");
        }
        if gamepad.just_pressed(bevy::input::gamepad::GamepadButton::West) {
            info!("west button pressed");
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger) {
            info!("left trigger dodge left presed");
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger) {
            info!("right trigger dodge right presed");
        }
        if gamepad.just_pressed(GamepadButton::LeftTrigger2) {
            info!("left trigger 2 grab");
        }
        if gamepad.just_pressed(GamepadButton::RightTrigger2) {
            info!("right trigger 2 grab");
        }
        if gamepad.just_pressed(GamepadButton::Start) {
            info!("start button");
        }
        if gamepad.just_pressed(GamepadButton::Select) {
            info!("select button");
        }
        if gamepad.just_pressed(GamepadButton::LeftThumb) {
            info!("left thumb button");
        }
        if gamepad.just_pressed(GamepadButton::RightThumb) {
            info!("right thumb button");
        }

        if let Some(left_x) = gamepad.get(GamepadAxis::LeftStickX)
            && left_x > AXIS_DEADZONE
        {
            info!("Left stick X: {left_x}");
        }
        if let Some(left_y) = gamepad.get(GamepadAxis::LeftStickY)
            && left_y > AXIS_DEADZONE
        {
            info!("Left stick Y: {left_y}");
        }
        if let Some(right_x) = gamepad.get(GamepadAxis::RightStickX)
            && right_x > AXIS_DEADZONE
        {
            info!("Left stick X: {right_x}");
        }
        if let Some(right_y) = gamepad.get(GamepadAxis::RightStickY)
            && right_y > AXIS_DEADZONE
        {
            info!("Left stick Y: {right_y}");
        }
    }

    fn input_handler(
        gamepads: Query<(&Name, &Gamepad)>,
        local_input_resource: Res<LocalInputResource>,
        local_lobby: Res<LocalLobbyConfiguration>,
        server_state: Res<State<ServerState>>,
    ) {
        gamepads
            .par_iter()
            .for_each(|(name, gamepad)| match get_controller_id(gamepad) {
                Ok(controller_id) => {
                    // If hosted locally we can save networking maybe?
                    if server_state.get().eq(&ServerState::Started) {
                        //TODO: local lobby self hosted property doesn't seem to be setting correctly
                        //here so use server state instead
                        // if local_lobby.hosted_locally {
                        if let Some(local_port) = local_input_resource
                            .controller_to_port_map
                            .get(&controller_id)
                        {
                            Self::local_controller_input(gamepad, controller_id, local_port.clone());
                        } else {
                            error!("could not handle input from name:{name} controllerId:{controller_id}");
                        }
                    } else {
                        todo!("controlling players when not self hosting not currently supported");
                    }
                }
                Err(error) => {
                    error!(
                        "Could not get controller id when registering input:{:?}",
                        error
                    );
                }
            });
    }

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
