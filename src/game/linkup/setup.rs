use bevy::prelude::*;

use crate::common::px::snap2;
use crate::common::render::UiFont;
use crate::common::theme::BORDER;
use crate::game::model::{AgeTier, GameEntity, GameKind};
use crate::game::puzzle::PuzzleControls;
use crate::game::puzzle::grid::{GridCursor, GridLayout};
use crate::game::storybook::StoryArt;

use super::components::*;
use super::constants::*;
use super::palette;
use super::resources::{LinkupStage, opening};

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    age: AgeTier,
) {
    commands.insert_resource(PuzzleControls::default());

    let (cols, rows) = grid_for(level, age);
    let tiles = opening(level, age, &mut rand::thread_rng());
    let layout = GridLayout::fit(cols, rows);
    art.grid_tray(commands, &layout, Color::srgb(0.34, 0.52, 0.47));
    let gap = (layout.cell_size * TILE_GAP_RATIO).max(BORDER);
    let tile = layout.cell_size - gap;

    for row in 0..rows {
        for col in 0..cols {
            let index = (row * cols + col) as usize;
            spawn_tile(
                commands,
                art,
                snap2(layout.cell_center(col, row)),
                tile,
                index,
                tiles[index],
            );
        }
    }
    spawn_cursor(commands, snap2(layout.cell_center(0, 0)), tile);
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::LinkUp,
        (LinkupHud, LinkupScoreHud, LinkupMessage),
    );

    let pairs_left = tiles.iter().filter(|tile| tile.is_some()).count() / 2;
    commands.insert_resource(LinkupStage {
        layout,
        cols,
        rows,
        tiles,
        shifts: shifts_for(level, age),
        cursor: GridCursor::new(0, 0),
        selected: None,
        path: Vec::new(),
        path_clock: 0.0,
        pairs_left,
        streak: 0,
        best_streak: 0,
        shuffles: 0,
        time_left: time_for(level, age),
        message: if level <= 2 {
            "拐弯不超过两次"
        } else if level <= 4 {
            "可以绕到棋盘外"
        } else {
            shifts_for(level, age)[0].hint()
        }
        .to_string(),
        message_clock: 2.4,
    });
}

fn spawn_tile(
    commands: &mut Commands,
    art: &StoryArt,
    center: Vec2,
    tile: f32,
    index: usize,
    pattern: Option<u8>,
) {
    commands.spawn((
        art.rounded(Vec2::splat(tile), palette::TILE_EDGE),
        Transform::from_translation(center.extend(0.0)),
        LinkTile { index },
        LinkTileEdge,
        GameEntity,
    ));
    commands.spawn((
        art.rounded(Vec2::splat(tile - 4.0), palette::TILE_FACE),
        Transform::from_translation(center.extend(0.1)),
        LinkTile { index },
        LinkTileFace,
        GameEntity,
    ));
    commands.spawn((
        art.collection
            .token(pattern.unwrap_or(0) as usize, tile * 0.76),
        Transform::from_translation(center.extend(0.5)),
        LinkTile { index },
        LinkTileIcon,
        GameEntity,
    ));
}

fn spawn_cursor(commands: &mut Commands, center: Vec2, tile: f32) {
    let parent = commands
        .spawn((
            Transform::from_translation(center.extend(6.0)),
            Visibility::default(),
            LinkCursor,
            GameEntity,
        ))
        .id();
    let thickness = BORDER;
    let half = tile * 0.5;
    for (dx, dy, w, h) in [
        (0.0, half, tile, thickness),
        (0.0, -half, tile, thickness),
        (-half, 0.0, thickness, tile),
        (half, 0.0, thickness, tile),
    ] {
        commands.spawn((
            Sprite::from_color(palette::CURSOR, Vec2::new(w, h)),
            Transform::from_xyz(dx, dy, 0.0),
            GameEntity,
            ChildOf(parent),
        ));
    }
}
