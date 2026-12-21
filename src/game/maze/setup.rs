use crate::common::px::snap2;
use crate::common::render::UiFont;
use crate::game::model::{AgeTier, GameEntity, GameKind};
use crate::game::puzzle::PuzzleControls;
use crate::game::puzzle::grid::GridLayout;
use crate::game::storybook::{self, StoryArt, TileArt};
use bevy::prelude::*;

use super::components::*;
use super::constants::*;
use super::generator::{cell_to_tile, generate, pick_key_tile, switches, tile_dims};
use super::palette;
use super::resources::MazeStage;

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    age: AgeTier,
) {
    commands.insert_resource(PuzzleControls::default());

    let (cells_w, cells_h) = cells_for(level, age);
    let (w, h) = tile_dims(cells_w, cells_h);
    let mut rng = rand::thread_rng();
    let walls = generate(cells_w, cells_h, &mut rng);
    let start = cell_to_tile(0, 0);
    let exit = cell_to_tile(cells_w - 1, cells_h - 1);
    let key = needs_key(level)
        .then(|| pick_key_tile(&walls, w, h, start, exit))
        .flatten();

    let switches = switches(&walls, w, level, key, exit, &mut rng);
    let layout = GridLayout::fit(w as i32, h as i32);
    let cell = layout.cell_size;

    let board_size = Vec2::new(w as f32, h as f32) * cell;
    let board_center =
        (layout.cell_center(0, 0) + layout.cell_center(w as i32 - 1, h as i32 - 1)) * 0.5;
    // 雾中的地块隐藏后只露出底板，墙边和脚印随各自瓦片一起隐藏。
    art.plaque(
        commands,
        board_center,
        board_size + Vec2::splat(14.0),
        palette::MIST,
        storybook::EDGE,
        -1.0,
    );
    if fog_radius(level, age).is_some() {
        // 未探索区域只显示绘本里的云雾，图案与通道、出口的位置无关。
        let mist = Sprite {
            rect: Some(Rect::new(415.0, 90.0, 1155.0, 335.0)),
            color: Color::srgb(0.35, 0.49, 0.54),
            ..StoryArt::picture(&art.meadow, board_size)
        };
        commands.spawn((
            mist,
            Transform::from_translation(board_center.extend(-0.7)),
            GameEntity,
        ));
    }
    for row in 0..h as i32 {
        for col in 0..w as i32 {
            let center = snap2(layout.cell_center(col, row));
            let tag = MazeTile { col, row };
            if walls[row as usize * w + col as usize] {
                let is_wall = |x: i32, y: i32| {
                    x >= 0
                        && y >= 0
                        && x < w as i32
                        && y < h as i32
                        && walls[y as usize * w + x as usize]
                };
                let edges = [(0, -1), (0, 1), (-1, 0), (1, 0)];
                let hedge = if edges
                    .iter()
                    .filter(|&&(dx, dy)| is_wall(col + dx, row + dy))
                    .count()
                    <= 1
                {
                    art.tile(TileArt::Hedge, cell)
                } else {
                    // 相邻墙取同一片树冠的相邻格，连续树篱的接缝不冒出重复的花。
                    let uv = Vec2::new((col % 3) as f32, (row % 3) as f32) * 96.0;
                    Sprite {
                        rect: Some(Rect::from_corners(uv, uv + 96.0)),
                        ..StoryArt::picture(&art.hedge, Vec2::splat(cell))
                    }
                };
                let id = commands
                    .spawn((
                        hedge,
                        Transform::from_translation(center.extend(0.1)),
                        tag,
                        GameEntity,
                    ))
                    .id();
                for (dx, dy) in edges {
                    if !is_wall(col + dx, row + dy) {
                        let thickness = (cell * 0.07).clamp(1.0, 3.5);
                        let pos = Vec2::new(dx as f32, -dy as f32) * (cell - thickness) * 0.5;
                        let dimensions = if dx == 0 {
                            Vec2::new(cell, thickness)
                        } else {
                            Vec2::new(thickness, cell)
                        };
                        let color = if dy < 0 {
                            palette::LEAF_LIGHT
                        } else {
                            palette::LEAF_EDGE
                        };
                        commands.spawn((
                            Sprite::from_color(color, dimensions),
                            Transform::from_translation(pos.extend(0.12)),
                            ChildOf(id),
                            GameEntity,
                        ));
                    }
                }
            } else {
                commands.spawn((
                    StoryArt::picture(&art.floor, Vec2::splat(cell)),
                    Transform::from_translation(center.extend(0.0)),
                    tag,
                    MazeFloor,
                    GameEntity,
                ));
            }
        }
    }

    let gate = if key.is_none() {
        TileArt::OpenGate
    } else {
        TileArt::ClosedGate
    };
    spawn_marker(
        commands,
        &layout,
        exit,
        art.tile(gate, cell * 0.97),
        MazeExit,
    );
    if let Some(key_tile) = key {
        spawn_marker(
            commands,
            &layout,
            key_tile,
            art.tile(TileArt::Key, cell * 0.79),
            MazeKey,
        );
    }
    for (index, switch) in switches.iter().enumerate() {
        let color = if index == 0 {
            Color::srgb(0.05, 0.40, 0.85)
        } else {
            Color::srgb(0.92, 0.32, 0.04)
        };
        let (x, y) = switch.pad;
        let center = layout.cell_center(x, y);
        let pad = commands
            .spawn((
                art.rounded(Vec2::splat(cell * 0.87), color),
                Transform::from_translation(center.extend(0.4)),
                MazeTile { col: x, row: y },
                GameEntity,
            ))
            .id();
        let (x, y) = switch.barrier;
        let horizontal = x % 2 == 0;
        let gate = commands
            .spawn((
                Sprite::from_color(color, Vec2::splat(cell * 0.96)),
                Transform::from_translation(layout.cell_center(x, y).extend(0.4)),
                MazeTile { col: x, row: y },
                MazeBarrier(index),
                GameEntity,
            ))
            .id();
        let symbol = if index == 0 { 6 } else { 0 };
        for (parent, scale) in [(pad, 0.64), (gate, 0.54)] {
            commands.spawn((
                art.collection
                    .form(symbol, Vec2::splat(cell * scale), Color::WHITE),
                Transform::from_xyz(0.0, 0.0, 0.1),
                ChildOf(parent),
            ));
        }
        for sign in [-1.0, 1.0] {
            let offset = if horizontal { Vec2::X } else { Vec2::Y };
            commands.spawn((
                Sprite::from_color(storybook::CREAM, (Vec2::splat(0.86) - offset * 0.75) * cell),
                Transform::from_translation((offset * sign * cell * 0.36).extend(0.1)),
                ChildOf(gate),
            ));
        }
    }
    let start_pos = snap2(layout.cell_center(start.0 as i32, start.1 as i32));
    commands.spawn((
        StoryArt::picture(&art.guide, Vec2::splat(cell * 0.90)),
        Transform::from_translation(start_pos.extend(1.0)),
        MazePlayer,
        GameEntity,
    ));
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::MazeRun,
        (MazeHud, MazeScoreHud, MazeMessage),
    );

    let total_time = time_for(level, age);
    let mut visited = vec![false; w * h];
    visited[start.1 * w + start.0] = true;
    commands.insert_resource(MazeStage {
        layout,
        cols: w as i32,
        rows: h as i32,
        walls,
        visited,
        player: (start.0 as i32, start.1 as i32),
        start: (start.0 as i32, start.1 as i32),
        exit: (exit.0 as i32, exit.1 as i32),
        key: key.map(|(x, y)| (x as i32, y as i32)),
        has_key: false,
        switches,
        active: None,
        destination: None,
        fog_radius: fog_radius(level, age),
        steps: 0,
        backtracks: 0,
        move_cd: 0.0,
        time_left: total_time,
        message: match level {
            1..=2 => "点直路上的格子走过去，路口自己选",
            3..=4 => "先找岔路里的钥匙，再去拱门",
            5..=6 => "踩蓝色圆钮开门，再拿钥匙",
            7 => "一次只能开一种颜色的门",
            _ => "找门上相同的图案，一次开一扇门",
        }
        .to_string(),
        message_clock: 2.4,
    });
}

fn spawn_marker<M: Component>(
    commands: &mut Commands,
    layout: &GridLayout,
    tile: (usize, usize),
    sprite: Sprite,
    marker: M,
) {
    let pos = snap2(layout.cell_center(tile.0 as i32, tile.1 as i32));
    commands.spawn((
        sprite,
        Transform::from_translation(pos.extend(0.4)),
        MazeTile {
            col: tile.0 as i32,
            row: tile.1 as i32,
        },
        marker,
        GameEntity,
    ));
}
