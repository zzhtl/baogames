use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::common::render::UiFont;
use crate::game::model::{GameEntity, GameKind};
use crate::game::storybook::{self, StoryArt};

use super::components::*;
use super::constants::*;
use super::resources::MemoryStage;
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
    let (cols, rows) = LEVEL_GRID[idx];
    let total_time = LEVEL_TIME[idx];

    let cell_size = (BOARD_W / cols as f32).min(BOARD_H / rows as f32);
    let card_size = cell_size * (1.0 - CARD_GAP_RATIO);
    let total_w = cell_size * cols as f32;
    let total_h = cell_size * rows as f32;
    let origin_x = -total_w * 0.5 + cell_size * 0.5;
    let origin_y = total_h * 0.5 - cell_size * 0.5 + BOARD_CENTER_Y;

    let pairs_total = (cols * rows) / 2;
    let pair_ids = shuffled_pair_ids(pairs_total);

    art.plaque(
        commands,
        Vec2::new(0.0, BOARD_CENTER_Y),
        Vec2::new(total_w, total_h) + Vec2::splat(8.0),
        Color::srgb(0.50, 0.65, 0.54),
        storybook::EDGE,
        -1.0,
    );
    for row in 0..rows as i32 {
        for col in 0..cols as i32 {
            let pid = pair_ids[(row as u32 * cols + col as u32) as usize];
            let center = Vec2::new(
                origin_x + col as f32 * cell_size,
                origin_y - row as f32 * cell_size,
            );
            spawn_card(commands, font, art, center, card_size, (col, row), pid);
        }
    }

    spawn_cursor(commands, Vec2::new(origin_x, origin_y), card_size);
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::MemoryMatch,
        (MemoryHud, MemoryScoreHud, MemoryMessage),
    );

    commands.insert_resource(MemoryStage {
        cols,
        rows,
        cell_size,
        origin: Vec2::new(origin_x, origin_y),
        pairs_total,
        pairs_done: 0,
        flips: 0,
        time_left: total_time,
        cursor_col: 0,
        cursor_row: 0,
        first_pick: None,
        second_pick: None,
        resolve_timer: 0.0,
        message: "先记住所有牌！".to_string(),
        message_clock: 2.4,
        preview_timer: PREVIEW_TIME,
        combo_streak: 0,
        best_combo: 0,
    });
}

/// 生成洗好牌的 pair_id 序列：每个 id 出现两次。抽出来便于单元测试。
pub fn shuffled_pair_ids(pairs_total: u32) -> Vec<u32> {
    let mut ids: Vec<u32> = (0..pairs_total).flat_map(|i| [i, i]).collect();
    let mut rng = thread_rng();
    ids.shuffle(&mut rng);
    ids
}

fn spawn_card(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    center: Vec2,
    size: f32,
    (col, row): (i32, i32),
    pair_id: u32,
) {
    // 父实体：透明 sprite 作占位，承载 Transform 与 Visibility，让子的 Inherited 生效。
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(size)),
            Transform::from_translation(center.extend(0.0)),
            MemoryCard {
                col,
                row,
                pair_id,
                state: CardState::FaceDown,
                feedback: 0.0,
            },
            CardFlip {
                shown: CardState::FaceUp,
                target: CardState::FaceUp,
                progress: 1.0,
            },
            GameEntity,
        ))
        .id();

    // 翻牌系统只切换三个正反面父节点，图案和字始终跟随同一面。
    for state in [CardState::FaceDown, CardState::FaceUp, CardState::Matched] {
        let matched = state == CardState::Matched;
        let back = state == CardState::FaceDown;
        let mut face = commands.spawn((
            art.collection.card(state as usize, size),
            Transform::from_xyz(0.0, 0.0, 0.1),
            if state == CardState::FaceUp {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            GameEntity,
            ChildOf(parent),
        ));
        match state {
            CardState::FaceDown => {
                face.insert(CardBack);
            }
            CardState::FaceUp => {
                face.insert(CardFace);
            }
            CardState::Matched => {
                face.insert(CardFaceMatched);
            }
        }
        let face = face.id();
        let id = pair_id as usize;
        commands.spawn((
            art.collection.token(
                if back { 2 } else { id },
                size * if back { 0.50 } else { 0.64 },
            ),
            Transform::from_xyz(0.0, if back { 0.0 } else { size * 0.10 }, 0.08),
            ChildOf(face),
            GameEntity,
        ));
        if !back {
            commands.spawn((
                Text2d::new(PAIR_CHARS[id]),
                crate::common::render::pixel_font(font, (size * 0.18).clamp(10.0, 20.0)),
                TextColor(storybook::INK),
                Transform::from_xyz(0.0, -size * 0.33, 0.12),
                ChildOf(face),
                GameEntity,
            ));
        }
        if matched {
            commands.spawn((
                Text2d::new("✓"),
                crate::common::render::pixel_font(font, size * 0.22),
                TextColor(storybook::PINE),
                Transform::from_xyz(size * 0.34, size * 0.31, 0.12),
                ChildOf(face),
                GameEntity,
            ));
        }
    }
}

fn spawn_cursor(commands: &mut Commands, origin: Vec2, card_size: f32) {
    let frame = card_size + 10.0;
    let bar = 4.0;
    // 4 条边：上、下、左、右。offset 是相对当前光标所在卡中心的位置偏移。
    let edges: [(Vec2, Vec2); 4] = [
        (Vec2::new(0.0, frame * 0.5), Vec2::new(frame + bar, bar)),
        (Vec2::new(0.0, -frame * 0.5), Vec2::new(frame + bar, bar)),
        (Vec2::new(-frame * 0.5, 0.0), Vec2::new(bar, frame + bar)),
        (Vec2::new(frame * 0.5, 0.0), Vec2::new(bar, frame + bar)),
    ];
    for (offset, size) in edges {
        commands.spawn((
            Sprite::from_color(COLOR_CURSOR, size),
            Transform::from_translation((origin + offset).extend(2.0)),
            CardCursor { offset },
            GameEntity,
        ));
    }
}
