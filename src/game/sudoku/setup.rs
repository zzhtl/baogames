use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::common::px::snap2;
use crate::common::render::{UiFont, rect, text_anchored};
use crate::common::theme::BORDER;
use crate::game::model::{AgeTier, GameEntity, GameKind};
use crate::game::puzzle::PuzzleControls;
use crate::game::puzzle::grid::{GridCursor, GridLayout};
use crate::game::storybook::{self, StoryArt};

use super::components::*;
use super::constants::*;
use super::generator::{carve, conflicts, full_solution};
use super::palette;
use super::resources::SudokuStage;

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    age: AgeTier,
) {
    commands.insert_resource(PuzzleControls::default());

    let spec = spec_for(level, age);
    let mut rng = rand::thread_rng();
    let (board, _) = carve(&full_solution(spec, &mut rng), spec, holes_for(level, age), &mut rng);
    let given: Vec<bool> = board.iter().map(|&value| value != 0).collect();

    let size = spec.size as i32;
    let layout = GridLayout::fit_in(size, size, BOARD_W, BOARD_H, BOARD_CENTER_Y);
    let cell = layout.cell_size;
    art.grid_tray(commands, &layout, storybook::EDGE);

    for row in 0..size {
        for col in 0..size {
            let index = spec.index(col as usize, row as usize);
            let center = snap2(layout.cell_center(col, row));
            rect(commands, center, Vec2::splat(cell), palette::CELL_LINE, GameEntity);
            commands.spawn((
                Sprite::from_color(
                    if given[index] {
                        palette::GIVEN_FILL
                    } else {
                        palette::CELL_FILL
                    },
                    Vec2::splat(cell - 1.8),
                ),
                Transform::from_translation(center.extend(0.1)),
                SudokuCell { index },
                SudokuCellFill,
                GameEntity,
            ));
            text_anchored(
                commands, font,
                &digit_label(board[index]),
                center,
                (cell * 0.53).clamp(19.0, 44.0),
                if given[index] {
                    palette::GIVEN_TEXT
                } else {
                    palette::FILLED_TEXT
                },
                Anchor::CENTER,
                GameEntity,
            )
            .insert((SudokuCell { index }, SudokuCellText));
        }
    }
    spawn_box_lines(commands, &layout, spec.box_w as i32, spec.box_h as i32);
    spawn_cursor(commands, snap2(layout.cell_center(0, 0)), cell);
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::Sudoku,
        (SudokuHud, SudokuScoreHud, SudokuMessage),
    );

    for digit in 0..=size {
        let key = digit_key(digit as u8, spec.size as u8);
        art.plaque(
            commands,
            key.center(),
            key.size(),
            storybook::CREAM,
            storybook::EDGE,
            0.0,
        );
        let label = if digit == 0 {
            "擦除".to_string()
        } else {
            digit.to_string()
        };
        crate::game::hud::hud_text(
            commands,
            font,
            hud_root,
            &label,
            key.center(),
            21.0,
            storybook::PINE,
            (),
        );
    }
    let total_time = time_for(level, age);
    let mut stage = SudokuStage {
        spec,
        layout,
        conflicts: conflicts(&board, spec),
        initial_board: board.clone(),
        board,
        given,
        cursor: GridCursor::new(0, 0),
        time_left: total_time,
        initial_time: total_time,
        mistakes: 0,
        message: "先点空格，再点右边的数字".to_string(),
        message_clock: 2.6,
    };
    stage.refresh_conflicts();
    commands.insert_resource(stage);
}

pub(super) fn digit_key(digit: u8, size: u8) -> Rect {
    let index = if digit == 0 { size } else { digit - 1 };
    let x = if digit == 0 && size.is_multiple_of(2) {
        273.0
    } else {
        240.0 + 66.0 * f32::from(index % 2)
    };
    let y = 33.0 * f32::from(size / 2) - 66.0 * f32::from(index / 2);
    Rect::from_center_size(Vec2::new(x, y), Vec2::splat(56.0))
}

pub fn digit_label(value: u8) -> String {
    if value == 0 {
        String::new()
    } else {
        value.to_string()
    }
}

/// 宫线画在格线之上：9×9 只有 16 像素格，不加粗分不出宫。
fn spawn_box_lines(commands: &mut Commands, layout: &GridLayout, box_w: i32, box_h: i32) {
    let total = layout.total_size();
    let center = Vec2::new(
        layout.origin.x + (layout.cols - 1) as f32 * layout.cell_size * 0.5,
        layout.origin.y - (layout.rows - 1) as f32 * layout.cell_size * 0.5,
    );
    let thickness = 3.5;
    let mut line = |pos: Vec2, size: Vec2| {
        commands.spawn((
            Sprite::from_color(palette::BOX_LINE, size),
            Transform::from_translation(snap2(pos).extend(0.4)),
            GameEntity,
        ));
    };
    for col in (0..=layout.cols).step_by(box_w.max(1) as usize) {
        let x = layout.origin.x - layout.cell_size * 0.5 + col as f32 * layout.cell_size;
        line(Vec2::new(x, center.y), Vec2::new(thickness, total.y + thickness));
    }
    for row in (0..=layout.rows).step_by(box_h.max(1) as usize) {
        let y = layout.origin.y + layout.cell_size * 0.5 - row as f32 * layout.cell_size;
        line(Vec2::new(center.x, y), Vec2::new(total.x + thickness, thickness));
    }
}

fn spawn_cursor(commands: &mut Commands, center: Vec2, cell: f32) {
    let parent = commands
        .spawn((
            Transform::from_translation(center.extend(5.0)),
            Visibility::default(),
            SudokuCursor,
            GameEntity,
        ))
        .id();
    let thickness = BORDER;
    let half = cell * 0.5;
    for (dx, dy, w, h) in [
        (0.0, half, cell, thickness),
        (0.0, -half, cell, thickness),
        (-half, 0.0, thickness, cell),
        (half, 0.0, thickness, cell),
    ] {
        commands.spawn((
            Sprite::from_color(palette::CURSOR, Vec2::new(w, h)),
            Transform::from_xyz(dx, dy, 0.0),
            GameEntity,
            ChildOf(parent),
        ));
    }
}
