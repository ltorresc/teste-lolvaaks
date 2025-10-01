// src/gamestates.rs

use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    SettingsMenu,
    Playing,
}

#[derive(Resource, Debug, Clone, Default)]
pub enum GameMode {
    #[default]
    StaticTargets,
    MovingTargets,
    FreeRoam, // <-- NOSSO NOVO MODO FOI ADICIONADO AQUI
}