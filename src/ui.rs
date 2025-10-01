// src/ui.rs

use bevy::prelude::*;
use crate::gamestates::GameState;

#[derive(Resource, Default)]
pub struct Score {
    pub value: u32,
}

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct GameUi;


pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<Score>()
            .add_systems(OnEnter(GameState::Playing), setup_game_ui)
            .add_systems(Update, update_score_ui.run_if(in_state(GameState::Playing)))
            .add_systems(OnExit(GameState::Playing), despawn_with::<GameUi>);
    }
}

fn setup_game_ui(mut commands: Commands) {
    commands.spawn((
        TextBundle::from_sections([
            TextSection::new("Pontos: ", TextStyle { font_size: 40.0, color: Color::WHITE, ..default() }),
            TextSection::new("0", TextStyle { font_size: 40.0, color: Color::GOLD, ..default() }),
        ]).with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        }),
        ScoreText,
        GameUi,
    ));
    commands.spawn((NodeBundle {
        style: Style {
            width: Val::Px(10.0), height: Val::Px(10.0),
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect { left: Val::Px(-5.0), top: Val::Px(-5.0), ..default() },
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        border_color: BorderColor(Color::WHITE),
        background_color: BackgroundColor(Color::rgba(1.0, 1.0, 1.0, 0.2)),
        ..default()
    }, GameUi));
}

fn update_score_ui(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        for mut text in query.iter_mut() {
            text.sections[1].value = score.value.to_string();
        }
    }
}

// CORREÇÃO FINAL: Garante que esta função seja pública
pub fn despawn_with<T: Component>(to_despawn: Query<Entity, With<T>>, mut commands: Commands) {
    for entity in &to_despawn {
        commands.entity(entity).despawn_recursive();
    }
}