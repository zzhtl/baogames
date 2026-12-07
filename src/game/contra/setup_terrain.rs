use bevy::prelude::*;

use crate::common::constants::{ARENA_H, ARENA_W};
use crate::game::model::GameEntity;
use crate::game::storybook::StoryArt;

use super::components::*;
use super::constants::*;
use super::palette::*;

pub fn spawn_background(commands: &mut Commands, art: &StoryArt, level: u8) {
    let tint = match (level.max(1) - 1) % 3 {
        0 => Color::WHITE,
        1 => Color::srgb(0.74, 0.88, 1.0),
        _ => Color::srgb(0.96, 0.70, 0.65),
    };
    let sprite = Sprite {
        color: tint,
        ..StoryArt::picture(
            &art.collection.jungle,
            Vec2::new(ARENA_W * 1.18, ARENA_H * 1.18),
        )
    };
    commands.spawn((
        sprite,
        Transform::from_xyz(0.0, 0.0, Z_BG),
        ContraBackground,
        GameEntity,
    ));
}

pub fn spawn_ground_run(
    commands: &mut Commands,
    art: &StoryArt,
    x_start: f32,
    x_end: f32,
    top_y: f32,
) {
    let w = x_end - x_start;
    let cx = (x_start + x_end) * 0.5;

    // 最后一片裁到陆地边缘，沟壑和桥仍对应原来的碰撞区域。
    let mut left = x_start;
    let mut flip = false;
    while left < x_end {
        let width = (x_end - left).min(720.0);
        let span = width / 720.0 * 960.0;
        let offset = if flip { 960.0 - span } else { 0.0 };
        let image = Sprite {
            rect: Some(Rect::new(offset, 0.0, offset + span, 384.0)),
            flip_x: flip,
            ..StoryArt::picture(&art.collection.cliff, Vec2::new(width, 282.0))
        };
        commands.spawn((
            image,
            Transform::from_xyz(left + width * 0.5, top_y - 141.0, Z_TILE),
            GameEntity,
        ));
        left += width;
        flip = !flip;
    }
    // 实体碰撞器（顶面对齐）
    let solid_h = 200.0;
    commands.spawn((
        Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::new(w, solid_h)),
        Transform::from_translation(Vec3::new(cx, top_y - solid_h * 0.5, Z_TILE - 0.1)),
        ContraSolid {
            size: Vec2::new(w, solid_h),
        },
        GameEntity,
    ));
}

pub fn spawn_water(commands: &mut Commands, art: &StoryArt, x_start: f32, x_end: f32) {
    let w = x_end - x_start;
    let cx = (x_start + x_end) * 0.5;
    let top_y = GROUND_TOP - 16.0;
    let h = 275.0;
    let river = Sprite {
        rect: Some(Rect::new(470.0, 130.0, 890.0, 630.0)),
        color: Color::srgb(0.69, 0.87, 0.88),
        ..StoryArt::picture(&art.collection.lagoon, Vec2::new(w, h))
    };
    commands.spawn((
        river,
        Transform::from_xyz(cx, top_y - h * 0.5, Z_TILE),
        GameEntity,
    ));
    // 顶部亮带
    commands.spawn((
        Sprite::from_color(COLOR_WATER_HI, Vec2::new(w, 4.0)),
        Transform::from_translation(Vec3::new(cx, top_y - 2.0, Z_TILE + 0.04)),
        GameEntity,
    ));
    // 4 行错位高光波纹
    for row in 0..4 {
        let row_y = top_y - 10.0 - row as f32 * 14.0;
        let phase_off = (row as f32) * 8.0;
        let spacing = 20.0 + (row as f32 % 2.0) * 6.0;
        let n = (w / spacing) as i32;
        for i in 0..n {
            let x = x_start + 6.0 + i as f32 * spacing + phase_off;
            if x > x_end - 6.0 {
                break;
            }
            let len = if (i + row) % 3 == 0 { 14.0 } else { 8.0 };
            commands.spawn((
                Sprite::from_color(COLOR_WATER_HI, Vec2::new(len, 2.0)),
                Transform::from_translation(Vec3::new(x, row_y, Z_TILE + 0.05)),
                GameEntity,
            ));
        }
    }
    // 顶端密集白色泡沫
    let n = (w / 8.0) as i32;
    for i in 0..n {
        let x = x_start + 4.0 + i as f32 * 8.0;
        let h_off = if i % 2 == 0 { 0.0 } else { 1.0 };
        commands.spawn((
            Sprite::from_color(COLOR_FOAM, Vec2::new(6.0, 2.0)),
            Transform::from_translation(Vec3::new(x, top_y + 1.0 + h_off, Z_TILE + 0.06)),
            GameEntity,
        ));
    }
    // 第二层小泡沫点（错位）
    for i in 0..n {
        if i % 3 != 1 {
            continue;
        }
        let x = x_start + 4.0 + i as f32 * 8.0;
        commands.spawn((
            Sprite::from_color(COLOR_FOAM, Vec2::new(2.0, 2.0)),
            Transform::from_translation(Vec3::new(x, top_y - 3.0, Z_TILE + 0.065)),
            GameEntity,
        ));
    }
}

pub fn spawn_bridge(commands: &mut Commands, art: &StoryArt, x_start: f32, x_end: f32) {
    let w = x_end - x_start;
    let cx = (x_start + x_end) * 0.5;
    spawn_water(commands, art, x_start, x_end);
    for side_x in [x_start + 4.0, x_end - 4.0] {
        commands.spawn((
            Sprite::from_color(COLOR_PALM_TRUNK, Vec2::new(6.0, 32.0)),
            Transform::from_translation(Vec3::new(side_x, GROUND_TOP + 16.0, Z_TILE + 0.10)),
            GameEntity,
        ));
    }
    // 桥面必须与陆地顶面齐平：低 1 单位会让站在桥上的人与陆地碰撞体重叠，
    // 每帧被沿 X 轴推回岸边，形成一堵走不过去的隐形墙。
    let plank_top = GROUND_TOP;
    commands.spawn((
        Sprite::from_color(COLOR_BRIDGE_ROPE, Vec2::new(w, 2.0)),
        Transform::from_translation(Vec3::new(cx, GROUND_TOP + 28.0, Z_TILE + 0.11)),
        GameEntity,
    ));
    let plank_h = 12.0;
    commands.spawn((
        Sprite::from_color(COLOR_BRIDGE_PLANK_DK, Vec2::new(w, plank_h)),
        Transform::from_translation(Vec3::new(cx, plank_top - plank_h * 0.5, Z_TILE + 0.13)),
        GameEntity,
    ));
    commands.spawn((
        Sprite::from_color(COLOR_BRIDGE_PLANK, Vec2::new(w, 5.0)),
        Transform::from_translation(Vec3::new(cx, plank_top - 2.5, Z_TILE + 0.14)),
        GameEntity,
    ));
    let n = (w / 16.0) as i32;
    for i in 1..n {
        let x = x_start + i as f32 * 16.0;
        commands.spawn((
            Sprite::from_color(COLOR_ROCK_OUT, Vec2::new(1.0, plank_h)),
            Transform::from_translation(Vec3::new(x, plank_top - plank_h * 0.5, Z_TILE + 0.15)),
            GameEntity,
        ));
    }
    for i in 0..((w / 32.0) as i32) {
        let x = x_start + 16.0 + i as f32 * 32.0;
        if x >= x_end - 6.0 {
            break;
        }
        commands.spawn((
            Sprite::from_color(COLOR_BRIDGE_ROPE, Vec2::new(1.0, 28.0)),
            Transform::from_translation(Vec3::new(x, GROUND_TOP + 14.0, Z_TILE + 0.12)),
            GameEntity,
        ));
    }
    commands.spawn((
        Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::new(w, plank_h)),
        Transform::from_translation(Vec3::new(cx, plank_top - plank_h * 0.5, Z_TILE - 0.1)),
        ContraSolid {
            size: Vec2::new(w, plank_h),
        },
        GameEntity,
    ));
}

pub fn spawn_platform(commands: &mut Commands, art: &StoryArt, center: Vec2, width: f32) {
    let h = 16.0;
    let size = Vec2::new(width, h);
    let grass = Sprite {
        rect: Some(Rect::new(80.0, 0.0, 80.0 + width * 1.4, 44.0)),
        ..StoryArt::picture(&art.collection.cliff, size)
    };
    commands.spawn((
        grass,
        Transform::from_xyz(center.x, center.y - h * 0.5, Z_PLATFORM),
        ContraSolid { size },
        GameEntity,
    ));
}
