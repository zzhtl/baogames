use bevy::prelude::*;

use crate::game::model::GameEntity;
use crate::game::storybook::{StoryArt, TileArt};

use super::components::*;
use super::constants::*;
use super::palette::*;

pub fn spawn_ground(commands: &mut Commands, art: &StoryArt, center: Vec2, level: u8, top: bool) {
    let col = (center.x / TILE).floor() as i32;
    let mut ground = art.collection.terrain(col, top, Vec2::splat(TILE + 0.1));
    ground.color = match level {
        2 => Color::srgb(0.65, 0.68, 0.84),
        4 => Color::srgb(0.76, 0.51, 0.52),
        _ => Color::WHITE,
    };
    commands.spawn((
        ground,
        Transform::from_translation(center.extend(Z_TILE)),
        Solid {
            size: Vec2::splat(TILE),
        },
        GroundTile,
        GameEntity,
    ));
}
pub fn spawn_brick(commands: &mut Commands, art: &StoryArt, center: Vec2) {
    commands.spawn((
        art.tile(TileArt::Brick, TILE + 0.5),
        Transform::from_translation(center.extend(Z_TILE)),
        Solid {
            size: Vec2::splat(TILE),
        },
        BrickTile,
        GameEntity,
    ));
}

pub fn spawn_question(
    commands: &mut Commands,
    art: &StoryArt,
    center: Vec2,
    content: QuestionContent,
) {
    let entity = commands
        .spawn((
            art.rounded(Vec2::splat(TILE), COLOR_QUESTION),
            Transform::from_translation(center.extend(Z_TILE)),
            Solid {
                size: Vec2::splat(TILE),
            },
            QuestionBlock {
                used: false,
                bump_t: 0.0,
                base_y: center.y,
                content,
                spawn_done: false,
            },
            GameEntity,
        ))
        .id();
    commands
        .spawn((
            Sprite::from_color(COLOR_QUESTION_DARK, Vec2::new(TILE, 4.0)),
            Transform::from_translation(Vec3::new(0.0, TILE * 0.5 - 2.0, 0.05)),
            GameEntity,
        ))
        .insert(ChildOf(entity));
    commands
        .spawn((
            Sprite::from_color(COLOR_QUESTION_DARK, Vec2::new(TILE, 4.0)),
            Transform::from_translation(Vec3::new(0.0, -TILE * 0.5 + 2.0, 0.05)),
            GameEntity,
        ))
        .insert(ChildOf(entity));
    let q_parts: [(f32, f32, f32, f32); 6] = [
        (0.0, 8.0, 10.0, 4.0),
        (5.0, 4.0, 4.0, 4.0),
        (0.0, 0.0, 4.0, 4.0),
        (0.0, -4.0, 4.0, 4.0),
        (-5.0, 8.0, 4.0, 4.0),
        (0.0, -10.0, 4.0, 4.0),
    ];
    for (dx, dy, w, h) in q_parts {
        commands
            .spawn((
                Sprite::from_color(COLOR_M_BLACK, Vec2::new(w, h)),
                Transform::from_translation(Vec3::new(dx, dy, 0.06)),
                GameEntity,
            ))
            .insert(ChildOf(entity));
    }
}

pub fn spawn_stone(commands: &mut Commands, art: &StoryArt, center: Vec2) {
    commands.spawn((
        art.tile(TileArt::Stone, TILE + 0.5),
        Transform::from_translation(center.extend(Z_TILE)),
        Solid {
            size: Vec2::splat(TILE),
        },
        StoneTile,
        GameEntity,
    ));
}

pub fn spawn_pipe_tile(commands: &mut Commands, center: Vec2) {
    commands.spawn((
        Sprite::from_color(COLOR_PIPE, Vec2::splat(TILE)),
        Transform::from_translation(center.extend(Z_PIPE)),
        Solid {
            size: Vec2::splat(TILE),
        },
        PipeTile,
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_PIPE_LIGHT, Vec2::new(4.0, TILE - 4.0)),
        Transform::from_translation(
            (center + Vec2::new(-TILE * 0.5 + 6.0, 0.0)).extend(Z_PIPE + 0.05),
        ),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_PIPE_DARK, Vec2::new(4.0, TILE - 4.0)),
        Transform::from_translation(
            (center + Vec2::new(TILE * 0.5 - 6.0, 0.0)).extend(Z_PIPE + 0.05),
        ),
        GameEntity,
    ));
}

pub fn spawn_castle(commands: &mut Commands, base_center: Vec2) {
    let cx = base_center.x;
    let cy = base_center.y + 32.0;
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE, Vec2::new(112.0, 96.0)),
        Transform::from_translation(Vec3::new(cx, cy, Z_DECOR)),
        GameEntity,
    ));
    for i in 0..5 {
        let dx = -48.0 + (i as f32) * 24.0;
        commands.spawn((
            Sprite::from_color(COLOR_CASTLE, Vec2::new(16.0, 12.0)),
            Transform::from_translation(Vec3::new(cx + dx, cy + 54.0, Z_DECOR)),
            GameEntity,
        ));
    }
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE, Vec2::new(36.0, 32.0)),
        Transform::from_translation(Vec3::new(cx, cy + 64.0, Z_DECOR)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE, Vec2::new(20.0, 16.0)),
        Transform::from_translation(Vec3::new(cx, cy + 86.0, Z_DECOR)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE_DARK, Vec2::new(24.0, 36.0)),
        Transform::from_translation(Vec3::new(cx, cy - 30.0, Z_DECOR + 0.05)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE_DARK, Vec2::new(24.0, 6.0)),
        Transform::from_translation(Vec3::new(cx, cy - 8.0, Z_DECOR + 0.05)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE_DARK, Vec2::new(8.0, 10.0)),
        Transform::from_translation(Vec3::new(cx - 32.0, cy + 12.0, Z_DECOR + 0.05)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_CASTLE_DARK, Vec2::new(8.0, 10.0)),
        Transform::from_translation(Vec3::new(cx + 32.0, cy + 12.0, Z_DECOR + 0.05)),
        GameEntity,
    ));
}

pub fn spawn_flag(commands: &mut Commands, col: i32) {
    let pole_x = col as f32 * TILE + TILE * 0.5;
    let pole_bottom_y = FLOOR_Y + TILE;
    let pole_top_y = FLOOR_Y + 10.0 * TILE;
    let pole_h = pole_top_y - pole_bottom_y;
    let pole_cy = (pole_top_y + pole_bottom_y) * 0.5;
    commands.spawn((
        Sprite::from_color(COLOR_FLAG_POLE, Vec2::new(4.0, pole_h)),
        Transform::from_translation(Vec3::new(pole_x, pole_cy, Z_FLAG)),
        FlagPole,
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_FLAG, Vec2::new(12.0, 12.0)),
        Transform::from_translation(Vec3::new(pole_x, pole_top_y + 6.0, Z_FLAG + 0.05)),
        GameEntity,
    ));
    let flag_y = pole_top_y - 12.0;
    commands.spawn((
        Sprite::from_color(COLOR_FLAG, Vec2::new(22.0, 16.0)),
        Transform::from_translation(Vec3::new(pole_x - 13.0, flag_y, Z_FLAG + 0.1)),
        FlagBanner {
            y_target: flag_y,
            speed: 0.0,
        },
        GameEntity,
    ));
}

pub fn spawn_dark_block(commands: &mut Commands, center: Vec2) {
    commands.spawn((
        Sprite::from_color(COLOR_DARK_BRICK, Vec2::splat(TILE)),
        Transform::from_translation(center.extend(Z_TILE)),
        Solid {
            size: Vec2::splat(TILE),
        },
        DarkBrick,
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_DARK_BRICK_LIGHT, Vec2::new(TILE - 4.0, 3.0)),
        Transform::from_translation(
            (center + Vec2::new(0.0, TILE * 0.5 - 3.0)).extend(Z_TILE + 0.05),
        ),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_DARK_BRICK_DARK, Vec2::new(TILE - 4.0, 3.0)),
        Transform::from_translation(
            (center + Vec2::new(0.0, -TILE * 0.5 + 3.0)).extend(Z_TILE + 0.05),
        ),
        GameEntity,
    ));
}

pub fn spawn_lava(commands: &mut Commands, center: Vec2) {
    commands.spawn((
        Sprite::from_color(COLOR_LAVA, Vec2::splat(TILE)),
        Transform::from_translation(center.extend(Z_TILE)),
        LavaTile,
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_LAVA_BRIGHT, Vec2::new(TILE, 4.0)),
        Transform::from_translation((center + Vec2::new(0.0, TILE * 0.4)).extend(Z_TILE + 0.05)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_LAVA_BRIGHT, Vec2::new(TILE * 0.4, 3.0)),
        Transform::from_translation((center + Vec2::new(-6.0, TILE * 0.2)).extend(Z_TILE + 0.05)),
        GameEntity,
    ));
    let _ = LAVA_DAMAGE;
}

pub fn spawn_moving_platform(commands: &mut Commands, center: Vec2, vertical: bool) {
    let size = Vec2::new(PLATFORM_W, PLATFORM_H);
    let initial_vel = if vertical {
        Vec2::new(0.0, PLATFORM_SPEED)
    } else {
        Vec2::new(PLATFORM_SPEED, 0.0)
    };
    let entity = commands
        .spawn((
            Sprite::from_color(COLOR_PLATFORM, size),
            Transform::from_translation(center.extend(Z_TILE)),
            Solid { size },
            MovingPlatform {
                vertical,
                center,
                vel: initial_vel,
                last_dx: 0.0,
                last_dy: 0.0,
            },
            GameEntity,
        ))
        .id();
    commands
        .spawn((
            Sprite::from_color(COLOR_PLATFORM_DARK, Vec2::new(PLATFORM_W, 2.0)),
            Transform::from_translation(Vec3::new(0.0, -PLATFORM_H * 0.5 + 1.0, 0.05)),
            GameEntity,
        ))
        .insert(ChildOf(entity));
    for i in 0..3 {
        commands
            .spawn((
                Sprite::from_color(COLOR_PLATFORM_DARK, Vec2::new(2.0, 4.0)),
                Transform::from_translation(Vec3::new(
                    -20.0 + (i as f32) * 20.0,
                    PLATFORM_H * 0.5 + 8.0,
                    0.05,
                )),
                GameEntity,
            ))
            .insert(ChildOf(entity));
    }
}
