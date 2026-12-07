use bevy::prelude::*;

#[derive(Component)]
pub struct SokoTileSprite;

#[derive(Component)]
pub struct SokoBox {
    pub index: usize,
    pub on_goal: bool,
    pub settle: f32,
}

#[derive(Component)]
pub struct SokoPlayer;

#[derive(Component)]
pub struct SokobanHud;

/// 底栏左侧的分数 / 纪录。
#[derive(Component)]
pub struct SokobanScoreHud;

#[derive(Component)]
pub struct SokobanMessage;
