use avian2d::{collision::collider::Collider, dynamics::rigid_body::RigidBody};
use bevy::{color::palettes::css::DARK_CYAN, prelude::*};

#[derive(Component)]
pub struct Stage;

#[derive(Component)]
pub struct StageBase;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MapMessage>();

        app.add_systems(Update, Self::spawn_message_reader);
    }
}

pub enum MapAction {
    Despawn,
    Spawn,
}

#[derive(Message)]
pub struct MapMessage {
    pub action: MapAction,
}

impl MapPlugin {
    fn spawn_message_reader(
        mut message_reader: MessageReader<MapMessage>,
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
        map_query: Query<Entity, With<Stage>>,
    ) {
        for message in message_reader.read() {
            match message.action {
                MapAction::Despawn => {
                    if map_query.is_empty() {
                        return;
                    }

                    match map_query.single() {
                        Ok(map_entity) => {
                            commands.entity(map_entity).despawn();
                            info!("despawned map");
                        }
                        Err(error) => {
                            error!("could not despawn map:{:?}", error);
                            return;
                        }
                    }
                }
                MapAction::Spawn => {
                    commands.spawn((
                        Stage,
                        Transform::from_xyz(0.0, -600.0, -5.0),
                        Visibility::Visible,
                        children![(
                            StageBase,
                            Mesh2d(meshes.add(Rectangle::new(800.0, 100.0))),
                            MeshMaterial2d(materials.add(ColorMaterial::from_color(DARK_CYAN))),
                            Collider::rectangle(800.0, 100.0),
                            RigidBody::Static
                        )],
                    ));
                }
            }
        }
    }
}
