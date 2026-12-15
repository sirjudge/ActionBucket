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
    ) {
        for message in message_reader.read() {
            match message.action {
                MapAction::Despawn => {
                    todo!("Despawning base not implemented");
                }
                MapAction::Spawn => {
                    commands.spawn((
                        Stage,
                        Transform::from_xyz(0.0, -600.0, -5.0),
                        Visibility::Visible,
                        children![
                            (
                                StageBase,
                                Mesh2d(meshes.add(Rectangle::new(800.0, 100.0))),
                                MeshMaterial2d(materials.add(ColorMaterial::from_color(DARK_CYAN))),
                            )
                        ],
                    ));
                }
            }
        }
    }
}
