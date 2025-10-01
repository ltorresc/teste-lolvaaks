// src/player.rs

use bevy::prelude::*;
use std::f32::consts::PI;
use bevy::input::mouse::MouseMotion;
use bevy::window::CursorGrabMode;
use bevy_rapier3d::prelude::*;
use crate::gamestates::{GameMode, GameState};
use crate::target::{Target, TARGET_RADIUS}; // A constante TARGET_RADIUS é importada aqui

#[derive(Resource)]
pub struct GameSettings {
    pub sensitivity: f32,
    pub fov: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self { sensitivity: 0.2, fov: 103.0 }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<GameSettings>()
            .add_event::<TargetHitEvent>()
            .add_systems(OnEnter(GameState::Playing), setup_player)
            .add_systems(Update, (
                player_look_system,
                player_movement_system,
                player_shoot_system,
                cursor_grab_system,
            ).run_if(in_state(GameState::Playing)));
    }
}

#[derive(Component)]
pub struct PlayerBody;

#[derive(Component)]
pub struct PlayerCamera;

#[derive(Event)]
pub struct TargetHitEvent { pub target_entity: Entity }

fn setup_player(
    mut commands: Commands,
    settings: Res<GameSettings>,
    game_mode: Res<GameMode>,
) {
    let fov_rad = (settings.fov.to_radians() / 2.0).tan();
    let vertical_fov = 2.0 * (fov_rad / (16.0 / 9.0)).atan();

    if matches!(*game_mode, GameMode::FreeRoam) {
        let player_spawn_point = Transform::from_xyz(0.0, 3.0, 0.0);

        commands.spawn((
            PlayerBody,
            RigidBody::KinematicPositionBased,
            Collider::capsule(Vec3::Y * 0.5, Vec3::Y * 1.5, 0.5),
            KinematicCharacterController {
                autostep: Some(CharacterAutostep {
                    max_height: CharacterLength::Absolute(0.5),
                    min_width: CharacterLength::Absolute(0.2),
                    ..default()
                }),
                ..default()
            },
            LockedAxes::ROTATION_LOCKED,
            SpatialBundle { transform: player_spawn_point, ..default() }
        )).with_children(|parent| {
            parent.spawn((
                PlayerCamera,
                Camera3dBundle {
                    projection: PerspectiveProjection { fov: vertical_fov, ..default() }.into(),
                    transform: Transform::from_xyz(0.0, 1.5, 0.0),
                    ..default()
                },
            ));
        });
    } else {
        commands.spawn((
            PlayerCamera,
            Camera3dBundle {
                projection: PerspectiveProjection { fov: vertical_fov, ..default() }.into(),
                transform: Transform::from_xyz(0.0, 1.0, 0.0).looking_at(Vec3::new(0.0, 1.0, -1.0), Vec3::Y),
                ..default()
            },
        ));
    }
}

fn player_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<&mut KinematicCharacterController, With<PlayerBody>>,
    player_transform_query: Query<&Transform, With<PlayerBody>>,
    time: Res<Time>,
) {
    let Ok(mut controller) = player_query.get_single_mut() else { return };
    let Ok(player_transform) = player_transform_query.get_single() else { return };

    let mut direction = Vec3::ZERO;
    let speed = 4.0;

    // CORREÇÃO: Adicionado '*' para dereferenciar Direction3d para Vec3
    let forward = *player_transform.forward();
    let right = *player_transform.right();

    if keyboard_input.pressed(KeyCode::KeyW) { direction += forward; }
    if keyboard_input.pressed(KeyCode::KeyS) { direction -= forward; }
    if keyboard_input.pressed(KeyCode::KeyA) { direction -= right; }
    if keyboard_input.pressed(KeyCode::KeyD) { direction += right; }

    controller.translation = Some(direction.normalize_or_zero() * speed * time.delta_seconds());
}

fn player_look_system(
    settings: Res<GameSettings>,
    mut mouse_motion_events: EventReader<MouseMotion>,
    mut body_query: Query<&mut Transform, (With<PlayerBody>, Without<PlayerCamera>)>,
    mut camera_query: Query<&mut Transform, (With<PlayerCamera>, Without<PlayerBody>)>,
) {
    if let Ok(mut body_transform) = body_query.get_single_mut() {
        // Lógica para o modo FreeRoam
        if let Ok(mut camera_transform) = camera_query.get_single_mut() {
            for event in mouse_motion_events.read() {
                let sensitivity = settings.sensitivity;
                let yaw_rad = (event.delta.x * sensitivity * 0.07).to_radians();
                let pitch_rad = (event.delta.y * sensitivity * 0.07).to_radians();

                body_transform.rotate_y(-yaw_rad);

                let (yaw, mut pitch, roll) = camera_transform.rotation.to_euler(EulerRot::YXZ);
                pitch -= pitch_rad;
                pitch = pitch.clamp(-PI / 2.0, PI / 2.0);
                camera_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
            }
        }
    } else if let Ok(mut camera_transform) = camera_query.get_single_mut() {
        // Lógica para modos sem movimento
        for event in mouse_motion_events.read() {
            let sensitivity = settings.sensitivity;
            let yaw_rad = (event.delta.x * sensitivity * 0.07).to_radians();
            let pitch_rad = (event.delta.y * sensitivity * 0.07).to_radians();
            camera_transform.rotate_y(-yaw_rad);
            // CORREÇÃO: Removido 'mut' de 'yaw' e 'roll' para corrigir o aviso
            let (yaw, mut pitch, roll) = camera_transform.rotation.to_euler(EulerRot::YXZ);
            pitch -= pitch_rad;
            pitch = pitch.clamp(-PI / 2.0, PI / 2.0);
            camera_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        }
    }
}

fn player_shoot_system(
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    camera_query: Query<&GlobalTransform, With<PlayerCamera>>,
    target_query: Query<(Entity, &GlobalTransform), With<Target>>,
    mut hit_event_writer: EventWriter<TargetHitEvent>,
) {
    if mouse_button_input.just_pressed(MouseButton::Left) {
        let Ok(camera_transform) = camera_query.get_single() else { return };
        let ray_origin = camera_transform.translation();
        let ray_direction = camera_transform.forward();

        let closest_hit = target_query.iter().filter_map(|(target_entity, target_transform)| {
            let distance_to_target = ray_origin.distance(target_transform.translation());
            let projection = (target_transform.translation() - ray_origin).dot(ray_direction);
            if projection < 0.0 { return None; }
            let distance_to_projection = (ray_origin + ray_direction * projection - target_transform.translation()).length();
            // CORREÇÃO: 'target::TARGET_RADIUS' para 'TARGET_RADIUS'
            if distance_to_projection < TARGET_RADIUS { Some((target_entity, distance_to_target)) } else { None }
        }).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        
        if let Some((hit_entity, _)) = closest_hit {
            hit_event_writer.send(TargetHitEvent { target_entity: hit_entity });
        }
    }
}

fn cursor_grab_system(mut windows: Query<&mut Window>, btn: Res<ButtonInput<KeyCode>>) {
    let Ok(mut window) = windows.get_single_mut() else { return };
    if btn.just_pressed(KeyCode::Escape) {
        window.cursor.grab_mode = if window.cursor.grab_mode == CursorGrabMode::Locked { CursorGrabMode::None } else { CursorGrabMode::Locked };
        window.cursor.visible = !window.cursor.visible;
    }
}