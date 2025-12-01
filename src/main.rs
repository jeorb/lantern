use bevy::{camera::ScalingMode, prelude::*};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, spin)
        .run();
}

#[derive(Component)]
struct Spinner;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Camera
    commands.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 6.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Ground
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20.0, 20.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.7, 0.3))),
    ));

    // Spinner
    let mut torus = Mesh::from(Torus::default());
    let cuboid = Mesh::from(Cuboid::default());
    let _ = torus.merge(&cuboid);
    commands.spawn((
        Mesh3d(meshes.add(torus)),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.2, 0.7))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Spinner,
    ));

    // Light
    commands.spawn((PointLight::default(), Transform::from_xyz(3.0, 8.0, 5.0)));
}

fn spin(mut query: Query<&mut Transform, With<Spinner>>, time: Res<Time>) {
    for mut transform in &mut query {
        transform.rotate_y(time.delta_secs());
        transform.rotate_x(time.delta_secs() / 2.0);
        transform.rotate_z(time.delta_secs() / 4.0);
    }
}
