use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::common::constants::Z_TEXT;
use crate::common::px::snap2;
use crate::common::render::{UiFont, pixel_font};
use crate::common::theme::BORDER;
use crate::game::model::{AgeTier, GameEntity, GameKind};
use crate::game::puzzle::PuzzleControls;
use crate::game::puzzle::grid::GridLayout;
use crate::game::storybook::StoryArt;
use bevy::text::FontHinting;

use super::components::*;
use super::constants::*;
use super::logic::{manhattan_lower_bound, shuffle};
use super::palette;
use super::resources::SlidingStage;

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    age: AgeTier,
) {
    commands.insert_resource(PuzzleControls::default());

    let size = size_for(level, age);
    let board = shuffle(size, shuffle_for(level, age), &mut rand::thread_rng());
    let layout = GridLayout::fit(size as i32, size as i32);
    let gap = (layout.cell_size * TILE_GAP_RATIO).max(BORDER);
    let tile = layout.cell_size - gap;

    // 棋盘底板：空格所在的凹槽要能看出来。
    art.grid_tray(commands, &layout, palette::BOARD_BACK);

    for (index, &value) in board.iter().enumerate() {
        if value == 0 {
            continue;
        }
        let (col, row) = ((index % size) as i32, (index / size) as i32);
        spawn_tile(
            commands,
            font,
            art,
            snap2(layout.cell_center(col, row)),
            tile,
            value,
        );
    }
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::Sliding,
        (SlidingHud, SlidingScoreHud, SlidingMessage),
    );

    let total_time = time_for(level, age);
    commands.insert_resource(SlidingStage {
        size,
        layout,
        lower_bound: manhattan_lower_bound(&board, size),
        initial_board: board.clone(),
        board,
        moves: 0,
        history: Vec::new(),
        time_left: total_time,
        message: "点空格旁边的数字滑动".to_string(),
        message_clock: 2.6,
    });
}

fn spawn_tile(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    center: Vec2,
    tile: f32,
    value: u8,
) {
    let parent = commands
        .spawn((
            Transform::from_translation(center.extend(1.0)),
            Visibility::default(),
            SlideTile { value },
            GameEntity,
        ))
        .id();
    commands.spawn((
        art.rounded(Vec2::splat(tile), palette::TILE_EDGE),
        Transform::from_xyz(0.0, 0.0, 0.0),
        SlideTile { value },
        SlideTileEdge,
        GameEntity,
        ChildOf(parent),
    ));
    commands.spawn((
        art.rounded(Vec2::splat(tile - 4.0), palette::TILE_FACE),
        Transform::from_xyz(0.0, 1.0, 0.1),
        SlideTile { value },
        SlideTileFace,
        GameEntity,
        ChildOf(parent),
    ));
    // 数字挂在**没有缩放**的父节点下，字号直接用实机值 —— 被 Transform 拉伸过的
    // Text2d 会糊（见 memory_match/setup.rs 的同类注释）。
    commands.spawn((
        Text2d::new(value.to_string()),
        pixel_font(font, (tile * 0.48).clamp(23.0, 48.0)),
        FontHinting::Enabled,
        Anchor::CENTER,
        TextColor(palette::TILE_TEXT),
        Transform::from_xyz(0.0, 0.0, Z_TEXT),
        GameEntity,
        ChildOf(parent),
    ));
}
