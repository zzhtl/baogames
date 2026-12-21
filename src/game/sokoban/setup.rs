use bevy::prelude::*;

use crate::common::render::UiFont;
use crate::game::model::{GameEntity, GameKind};
use crate::game::storybook::{self, StoryArt, TileArt};

use super::components::*;
use super::constants::*;
use super::resources::{SokobanStage, Tile};
use crate::game::puzzle::PuzzleControls;
pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
) {
    commands.insert_resource(PuzzleControls::default());
    let idx = (level.clamp(1, 10) - 1) as usize;
    let lines = LEVELS[idx];
    let (cols, rows, tiles, boxes, player) = parse_level(lines);

    let cell_size = (BOARD_W / cols as f32).min(BOARD_H / rows as f32);
    let total_w = cell_size * cols as f32;
    let total_h = cell_size * rows as f32;
    let origin = Vec2::new(
        -total_w * 0.5 + cell_size * 0.5,
        total_h * 0.5 - cell_size * 0.5 + BOARD_CENTER_Y,
    );

    art.plaque(
        commands,
        Vec2::new(0.0, BOARD_CENTER_Y),
        Vec2::new(total_w, total_h) + Vec2::splat(12.0),
        Color::srgb(0.39, 0.45, 0.35),
        storybook::EDGE,
        -1.0,
    );
    for r in 0..rows as i32 {
        for c in 0..cols as i32 {
            let tile = tiles[(r as u32 * cols + c as u32) as usize];
            let center = Vec2::new(
                origin.x + c as f32 * cell_size,
                origin.y - r as f32 * cell_size,
            );
            let mut floor = StoryArt::picture(&art.floor, Vec2::splat(cell_size));
            floor.color = if (c + r) % 2 == 0 {
                Color::srgb(0.88, 0.97, 0.92)
            } else {
                Color::srgb(0.91, 0.99, 0.94)
            };
            commands.spawn((
                floor,
                Transform::from_translation(center.extend(0.0)),
                SokoTileSprite,
                GameEntity,
            ));
            let overlay = match tile {
                Tile::Wall => Some(art.tile(TileArt::Stone, cell_size)),
                Tile::Goal => Some(art.tile(TileArt::Target, cell_size * 0.78)),
                Tile::Floor => None,
            };
            if let Some(mut sprite) = overlay {
                sprite.flip_x = tile == Tile::Wall && (c + 2 * r) % 3 == 0;
                commands.spawn((
                    sprite,
                    Transform::from_translation(center.extend(0.15)),
                    GameEntity,
                ));
            }
        }
    }

    for (i, &(c, r)) in boxes.iter().enumerate() {
        let center = Vec2::new(
            origin.x + c as f32 * cell_size,
            origin.y - r as f32 * cell_size,
        );
        let on_goal = tiles[(r as u32 * cols + c as u32) as usize] == Tile::Goal;
        let frame = if on_goal {
            TileArt::Delivered
        } else {
            TileArt::Parcel
        };
        commands.spawn((
            art.tile(frame, cell_size * 0.87),
            Transform::from_translation(center.extend(0.5)),
            SokoBox {
                index: i,
                on_goal,
                settle: 0.0,
            },
            GameEntity,
        ));
    }

    let player_center = Vec2::new(
        origin.x + player.0 as f32 * cell_size,
        origin.y - player.1 as f32 * cell_size,
    );
    commands.spawn((
        StoryArt::picture(&art.guide, Vec2::splat(cell_size * 0.82)),
        Transform::from_translation(player_center.extend(1.0)),
        SokoPlayer,
        GameEntity,
    ));
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::Sokoban,
        (SokobanHud, SokobanScoreHud, SokobanMessage),
    );

    let total_time = LEVEL_TIME[idx];
    commands.insert_resource(SokobanStage {
        cols,
        rows,
        cell_size,
        origin,
        tiles,
        initial_boxes: boxes.clone(),
        initial_player: player,
        initial_time: total_time,
        boxes,
        player,
        moves: 0,
        pushes: 0,
        time_left: total_time,
        move_cd: 0.0,
        message: "点相邻格子移动或推箱".to_string(),
        message_clock: 2.4,
        history: Vec::new(),
    });
}

/// 解析关卡字符串。抽出来便于单元测试。
pub fn parse_level(lines: &[&str]) -> (u32, u32, Vec<Tile>, Vec<(i32, i32)>, (i32, i32)) {
    let rows = lines.len() as u32;
    let cols = lines
        .iter()
        .map(|s| s.chars().count() as u32)
        .max()
        .unwrap_or(0);
    let mut tiles = vec![Tile::Floor; (cols * rows) as usize];
    let mut boxes: Vec<(i32, i32)> = Vec::new();
    let mut player: (i32, i32) = (0, 0);
    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let i = r * cols as usize + c;
            match ch {
                '#' => tiles[i] = Tile::Wall,
                '.' => tiles[i] = Tile::Goal,
                '$' => {
                    tiles[i] = Tile::Floor;
                    boxes.push((c as i32, r as i32));
                }
                '*' => {
                    tiles[i] = Tile::Goal;
                    boxes.push((c as i32, r as i32));
                }
                '@' => {
                    tiles[i] = Tile::Floor;
                    player = (c as i32, r as i32);
                }
                '+' => {
                    tiles[i] = Tile::Goal;
                    player = (c as i32, r as i32);
                }
                _ => tiles[i] = Tile::Floor,
            }
        }
        // 行尾不足补齐为 Floor（vec! 已默认 Floor，无需处理）
    }
    (cols, rows, tiles, boxes, player)
}
