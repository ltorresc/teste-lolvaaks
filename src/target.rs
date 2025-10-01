// src/target.rs

use bevy::prelude::*;
use crate::gamestates::{GameMode, GameState};
use crate::player::TargetHitEvent;
use crate::ui::Score;

pub const TARGET_RADIUS: f32 = 0.5;

pub struct TargetPlugin;

impl Plugin for TargetPlugin {
    fn build(&self, app: &mut App) {
        app
            // CORREÇÃO: Removida a inicialização do GameMode daqui
            .add_systems(OnEnter(GameState::Playing), spawn_initial_targets)
            .add_systems(Update, (target_hit_system, move_targets_system).run_if(in_state(GameState::Playing)));
    }
}

#[derive(Component)]
pub struct Target;

#[derive(Component)]
pub struct Velocity(pub Vec3);

fn move_targets_system(mut query: Query<(&mut Transform, &Velocity), With<Target>>, time: Res<Time>) {
    for (mut transform, velocity) in query.iter_mut() {
        transform.translation += velocity.0 * time.delta_seconds();
    }
}

fn spawn_target(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    game_mode: &Res<GameMode>,
) {
    let x = (rand::random::<f32>() - 0.5) * 20.0;
    let y = rand::random::<f32>() * 3.0 + 0.5;
    let z = (rand::random::<f32>() * -15.0) - 5.0;

    let mut target_entity = commands.spawn((
        PbrBundle {
            mesh: meshes.add(Sphere::new(TARGET_RADIUS)),
            material: materials.add(Color::rgb(1.0, 0.2, 0.2)),
            transform: Transform::from_xyz(x, y, z),
            ..default()
        },
        Target,
    ));

    if let GameMode::MovingTargets = **game_mode {
        let vel_x = (rand::random::<f32>() - 0.5) * 5.0;
        let vel_y = (rand::random::<f32>() - 0.5) * 5.0;
        target_entity.insert(Velocity(Vec3::new(vel_x, vel_y, 0.0)));
    }
}

fn spawn_initial_targets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game_mode: Res<GameMode>,
) {
    if matches!(*game_mode, GameMode::FreeRoam) {
        return;
    }
    for _ in 0..5 {
        spawn_target(&mut commands, &mut meshes, &mut materials, &game_mode);
    }
}

fn target_hit_system(
    mut commands: Commands,
    mut hit_event_reader: EventReader<TargetHitEvent>,
    mut score: ResMut<Score>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game_mode: Res<GameMode>,
) {
    for event in hit_event_reader.read() {
        commands.entity(event.target_entity).despawn();
        score.value += 1;
        
        if !matches!(*game_mode, GameMode::FreeRoam) {
            spawn_target(&mut commands, &mut meshes, &mut materials, &game_mode);
        }
    }
}