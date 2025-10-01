// src/main.rs

use bevy::{app::AppExit, prelude::*, render::mesh::Indices};
use bevy_rapier3d::prelude::*;
use gamestates::{GameMode, GameState};
use player::GameSettings; 
mod player;
mod target;
mod ui;
mod gamestates;
use player::PlayerPlugin;
use target::TargetPlugin;
use ui::UiPlugin;
use ui::despawn_with; 

// --- Componentes ---
#[derive(Component)]
struct MainMenu;

#[derive(Component, Clone)]
enum MainMenuButtonAction { Play(GameMode), Settings, Quit }

#[derive(Component)]
struct SettingsMenu;

#[derive(Component)]
enum SettingsButtonAction { SensUp, SensDown, FovUp, FovDown, Back }

#[derive(Component)]
struct SensText;
#[derive(Component)]
struct FovText;

#[derive(Component)]
struct GameMap;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rust Aim Trainer".into(),
                present_mode: bevy::window::PresentMode::Immediate, 
                ..default()
            }),
            ..default()
        }))
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
        .add_plugins(RapierDebugRenderPlugin::default())
        
        // CORREÇÃO: Inicializa os recursos críticos aqui no main
        .init_state::<GameState>()
        .init_resource::<GameMode>() 
        
        .add_systems(Startup, setup_scene)
        // Menus
        .add_systems(OnEnter(GameState::MainMenu), setup_main_menu)
        .add_systems(Update, main_menu_interaction.run_if(in_state(GameState::MainMenu)))
        .add_systems(OnExit(GameState::MainMenu), despawn_with::<MainMenu>)
        .add_systems(OnEnter(GameState::SettingsMenu), setup_settings_menu)
        .add_systems(Update, (settings_menu_interaction, update_settings_display).run_if(in_state(GameState::SettingsMenu)))
        .add_systems(OnExit(GameState::SettingsMenu), despawn_with::<SettingsMenu>)
        
        // Jogo
        .add_plugins((PlayerPlugin, TargetPlugin, UiPlugin))
        .add_systems(OnEnter(GameState::Playing), spawn_map_by_gamemode)
        .add_systems(Update, spawn_map_colliders)
        .add_systems(OnExit(GameState::Playing), (
            despawn_with::<player::PlayerBody>,
            despawn_with::<target::Target>,
            despawn_with::<GameMap>,
        ))
        .run();
}

fn spawn_map_by_gamemode(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
    game_mode: Res<GameMode>,
) {
    if matches!(*game_mode, GameMode::FreeRoam) {
        commands.spawn((
            SceneBundle {
                scene: asset_server.load("meu_mapa.glb#Scene0"),
                ..default()
            },
            GameMap,
        ));
    }
}

fn spawn_map_colliders(
    mut commands: Commands,
    map_query: Query<Entity, Added<GameMap>>,
    children_query: Query<&Children>,
    mesh_handles_query: Query<&Handle<Mesh>>,
    meshes: Res<Assets<Mesh>>,
) {
    for map_entity in map_query.iter() {
        for child_entity in children_query.iter_descendants(map_entity) {
            if let Ok(mesh_handle) = mesh_handles_query.get(child_entity) {
                if let Some(mesh) = meshes.get(mesh_handle) {
                    let vertices: Vec<Vec3> = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|attr| attr.as_float3()).map(|data| data.into_iter().map(|v| Vec3::from(*v)).collect()).unwrap_or_default();
                    if let Some(Indices::U32(indices)) = mesh.indices() {
                        let triangle_indices: Vec<[u32; 3]> = indices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
                        if !vertices.is_empty() && !triangle_indices.is_empty() {
                            let collider = Collider::trimesh(vertices, triangle_indices);
                            commands.entity(child_entity).insert((collider, RigidBody::Fixed));
                        }
                    }
                }
            }
        }
    }
}

fn setup_scene(mut commands: Commands) {
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 1000.0,
    });
}

// --- Funções de Menu e Configurações ---
fn setup_main_menu(mut commands: Commands) {
    commands.spawn((Camera2dBundle::default(), MainMenu));
    let button_style = Style { width: Val::Px(250.0), height: Val::Px(65.0), margin: UiRect::all(Val::Px(10.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
    let text_style = TextStyle { font_size: 40.0, color: Color::BLACK, ..default() };
    commands.spawn((NodeBundle { style: Style { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, ..default() }, MainMenu,))
        .with_children(|parent| {
            parent.spawn((ButtonBundle { style: button_style.clone(), background_color: Color::GRAY.into(), ..default() }, MainMenuButtonAction::Play(GameMode::StaticTargets),)).with_children(|p| { p.spawn(TextBundle::from_section("Alvos Estáticos", text_style.clone())); });
            parent.spawn((ButtonBundle { style: button_style.clone(), background_color: Color::GRAY.into(), ..default() }, MainMenuButtonAction::Play(GameMode::MovingTargets),)).with_children(|p| { p.spawn(TextBundle::from_section("Alvos Móveis", text_style.clone())); });
            parent.spawn((ButtonBundle { style: button_style.clone(), background_color: Color::GRAY.into(), ..default() }, MainMenuButtonAction::Play(GameMode::FreeRoam),)).with_children(|p| { p.spawn(TextBundle::from_section("Andar no Mapa", text_style.clone())); });
            parent.spawn((ButtonBundle { style: button_style.clone(), background_color: Color::GRAY.into(), ..default() }, MainMenuButtonAction::Settings,)).with_children(|p| { p.spawn(TextBundle::from_section("Configurações", text_style.clone())); });
            parent.spawn((ButtonBundle { style: button_style.clone(), background_color: Color::GRAY.into(), ..default() }, MainMenuButtonAction::Quit,)).with_children(|p| { p.spawn(TextBundle::from_section("Sair", text_style.clone())); });
        });
}

fn main_menu_interaction(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor, &MainMenuButtonAction), (Changed<Interaction>, With<Button>)>,
    mut next_state: ResMut<NextState<GameState>>,
    mut game_mode: ResMut<GameMode>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut color, action) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                match action {
                    MainMenuButtonAction::Play(selected_mode) => { *game_mode = selected_mode.clone(); next_state.set(GameState::Playing); }
                    MainMenuButtonAction::Settings => { next_state.set(GameState::SettingsMenu); }
                    MainMenuButtonAction::Quit => { exit.send(AppExit); }
                }
            }
            Interaction::Hovered => *color = Color::rgb(0.6, 0.6, 0.6).into(),
            Interaction::None => *color = Color::GRAY.into(),
        }
    }
}

fn setup_settings_menu(mut commands: Commands, settings: Res<GameSettings>) {
    commands.spawn((Camera2dBundle::default(), SettingsMenu));
    let button_style = Style { width: Val::Px(50.0), height: Val::Px(50.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, margin: UiRect { left: Val::Px(10.0), right: Val::Px(10.0), top: Val::Px(0.0), bottom: Val::Px(0.0) }, ..default()};
    let text_style = TextStyle { font_size: 32.0, color: Color::WHITE, ..default() };
    let row_style = Style { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, margin: UiRect::all(Val::Px(10.0)), ..default()};
    commands.spawn((NodeBundle { style: Style { width: Val::Percent(100.0), height: Val::Percent(100.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_direction: FlexDirection::Column, ..default()}, ..default() }, SettingsMenu))
        .with_children(|parent| {
            parent.spawn(NodeBundle{ style: row_style.clone(), ..default()}).with_children(|p| {
                p.spawn(TextBundle::from_section("Sensibilidade:", text_style.clone()));
                p.spawn((ButtonBundle{ style: button_style.clone(), ..default()}, SettingsButtonAction::SensDown)).with_children(|p| {p.spawn(TextBundle::from_section("-", text_style.clone()));});
                p.spawn((TextBundle::from_section(format!("{:.2}", settings.sensitivity), text_style.clone()), SensText));
                p.spawn((ButtonBundle{ style: button_style.clone(), ..default()}, SettingsButtonAction::SensUp)).with_children(|p| {p.spawn(TextBundle::from_section("+", text_style.clone()));});
            });
            parent.spawn(NodeBundle{ style: row_style, ..default()}).with_children(|p| {
                p.spawn(TextBundle::from_section("FOV:", text_style.clone()));
                p.spawn((ButtonBundle{ style: button_style.clone(), ..default()}, SettingsButtonAction::FovDown)).with_children(|p| {p.spawn(TextBundle::from_section("-", text_style.clone()));});
                p.spawn((TextBundle::from_section(format!("{:.0}", settings.fov), text_style.clone()), FovText));
                p.spawn((ButtonBundle{ style: button_style.clone(), ..default()}, SettingsButtonAction::FovUp)).with_children(|p| {p.spawn(TextBundle::from_section("+", text_style.clone()));});
            });
            parent.spawn((ButtonBundle{ style: Style {width: Val::Px(150.0), height: Val::Px(65.0), margin: UiRect::all(Val::Px(20.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default()}, ..default()}, SettingsButtonAction::Back))
                  .with_children(|p| {p.spawn(TextBundle::from_section("Voltar", TextStyle {font_size: 40.0, ..text_style}));});
        });
}

fn settings_menu_interaction(
    interaction_query: Query<(&Interaction, &SettingsButtonAction), (Changed<Interaction>, With<Button>)>,
    mut settings: ResMut<GameSettings>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (interaction, action) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            match action {
                SettingsButtonAction::SensUp => settings.sensitivity += 0.05,
                SettingsButtonAction::SensDown => settings.sensitivity = (settings.sensitivity - 0.05).max(0.01),
                SettingsButtonAction::FovUp => settings.fov = (settings.fov + 1.0).min(120.0),
                SettingsButtonAction::FovDown => settings.fov = (settings.fov - 1.0).max(80.0),
                SettingsButtonAction::Back => next_state.set(GameState::MainMenu),
            }
        }
    }
}

fn update_settings_display(
    settings: Res<GameSettings>,
    mut sens_text: Query<&mut Text, (With<SensText>, Without<FovText>)>,
    mut fov_text: Query<&mut Text, With<FovText>>,
) {
    if settings.is_changed() {
        if let Ok(mut text) = sens_text.get_single_mut() {
            text.sections[0].value = format!("{:.2}", settings.sensitivity);
        }
        if let Ok(mut text) = fov_text.get_single_mut() {
            text.sections[0].value = format!("{:.0}", settings.fov);
        }
    }
}