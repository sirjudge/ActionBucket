use crate::{
    game::{
        fighter::Fighter,
        fighter_actions::FighterAction,
        fighter_data_loader::get_fighter_list,
        map::{MapAction, MapMessage},
        state::GameState,
    }, infra::constants::{BASE_PLAYER_JUMP, BASE_PLAYER_SPEED, GRAVITY}, systems::{
        inputs::controller_port::PlayerControllerPort,
        server::{server_resource::ServerResource, server_state::ServerState},
    },
};
use avian2d::{collision::collider::Collider, dynamics::rigid_body::{Friction, GravityScale, LinearVelocity, LockedAxes, RigidBody}, interpolation::TransformInterpolation};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::collections::VecDeque;

#[derive(Component)]
pub struct InGamePlugin;

#[derive(Component)]
pub struct InGameUi;

#[derive(Resource, Default)]
pub struct FightResource {
    fighter_list: HashMap<i16, Fighter>,
    spawn_queue: VecDeque<(PlayerControllerPort, Fighter)>,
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
        app.add_message::<InGameInputMessage>();

        app.insert_resource(FightResource {
            ..Default::default()
        })
        .insert_state(MatchState::Uninitialized);

        app.add_systems(Update, Self::state_update);

        app.add_systems(
            Update,
            (Self::spawn_queue, Self::input_message_reader)
                .chain()
                .run_if(in_state(GameState::InMatch)),
        );
    }
}

#[derive(Message, Debug)]
pub struct InGameInputMessage {
    pub fighter_action: FighterAction,
    pub controller_id: String,
    pub player_port: PlayerControllerPort,
    pub movement: Option<Vec2>,
}

impl InGamePlugin {
    fn input_message_reader(
        mut fighters: Query<(&PlayerControllerPort, &Fighter, &mut LinearVelocity)>,
        mut input_message_reader: MessageReader<InGameInputMessage>,
        server_state: Res<State<ServerState>>,
    ) {
        if !server_state.eq(&ServerState::Started) {
            // todo!("handling in game inputs when the server is not already started locally is not currently supported");
            return;
        }

        for message in input_message_reader.read() {
            info!("Received input message:{:?}", message);
            let Some((_, fighter, mut linear_velocity)) = fighters
                .iter_mut()
                .find(|(port, _, _)| **port == message.player_port)
            else {
                warn!("No fighter spawned for port {:?}", message.player_port);
                continue;
            };

            match message.fighter_action {
                FighterAction::Movement => {
                    if let Some(direction_vector) = message.movement {
                        let speed =
                            BASE_PLAYER_SPEED * fighter.fighter_stats.base_speed_multiplier as f32;
                        linear_velocity.x = direction_vector.x * speed;
                    }
                    else {
                        linear_velocity.x = 0.0;
                    }
                }
                FighterAction::Jump => {
                    linear_velocity.y = BASE_PLAYER_JUMP;
                }
                other => debug!("Unhandled action {:?} for {:?}", other, message.player_port),
            }
        }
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

    //TODO: Need to figure out a better collider than just this. 
    //our sprites are 64px by 64 px as the base size so this circle probably covers maybe
    //enough?
    fn spawn_fighter(
        fighter: Fighter,
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        window: Single<&Window>,
        player_controller_port: PlayerControllerPort,
    ) {
        let fighter_weight = GRAVITY * fighter.fighter_stats.base_weight;
        let spawn_coords = Self::generate_spawn_coords(window);
        let fighter_sprite_path = fighter.fighter_stats.sprite_path.clone();

        commands.spawn((
            Sprite::from_image(asset_server.load(fighter_sprite_path)),
            fighter,
            player_controller_port,
            Transform::from_xyz(spawn_coords.x, spawn_coords.y, spawn_coords.z),
            RigidBody::Dynamic,
            Collider::circle(32.0),
            TransformInterpolation,
            LinearVelocity::ZERO,
            LockedAxes::ROTATION_LOCKED,
            //TODO: These will be good to tweak as needed
            Friction::new(0.5),
            GravityScale(fighter_weight),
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
        mut spawn_map_message_writer: MessageWriter<MapMessage>,
    ) {
        match game_state.get() {
            GameState::MatchStarting => {
                match match_state.get() {
                    MatchState::Uninitialized => {
                        //initialize
                        info!("starting match initialization");
                        Self::initialize_match(fight_resource, lobby);

                        //TODO: send spawn map message here
                        spawn_map_message_writer.write(MapMessage {
                            action: MapAction::Spawn,
                        });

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
            GameState::GameOver => {
                spawn_map_message_writer.write(MapMessage {
                    action: MapAction::Despawn,
                });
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
