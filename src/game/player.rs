use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

pub fn create_player(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    println!("Chargement du player...");
    commands.spawn((
        Player,
        Sprite {
            image: asset_server.load("player.png"),
            custom_size: Some(Vec2::new(50.0, 50.0)),
            ..default()
        },
        Transform::from_xyz(2303.0, 1684.0, 5.0),
    ));
}


pub fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let mut transform = query.single_mut().unwrap();

    let mut direction = Vec3::ZERO;

    if keyboard.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    transform.translation += direction.normalize_or_zero()
}

pub fn camera_follow(
    player_query: Query<&Transform, (With<Player>, Without<Camera>)>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
) {
    let player_transform = player_query.single();
    let camera_transform = camera_query.single_mut();

    if let (Ok(player_transform), Ok(mut camera_transform)) =
        (player_transform, camera_transform)
    {
        camera_transform.translation.x = player_transform.translation.x;
        camera_transform.translation.y = player_transform.translation.y;
    }
}