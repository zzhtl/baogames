use bevy::prelude::*;

// 关卡棋盘：每关 (cols, rows)，cols*rows 必须为偶数。
pub const LEVEL_GRID: [(u32, u32); 10] = [
    (4, 3),
    (4, 4),
    (5, 4),
    (6, 4),
    (6, 5),
    (6, 6),
    (7, 6),
    (8, 6),
    (8, 6),
    (8, 6),
];

// 关卡限时（秒）。后期同样棋盘下时间逐渐变紧。
pub const LEVEL_TIME: [f32; 10] = [
    90.0, 90.0, 100.0, 110.0, 130.0, 150.0, 170.0, 200.0, 170.0, 140.0,
];

// 棋盘区可用空间（中心居中）。
pub const BOARD_W: f32 = 880.0;
pub const BOARD_H: f32 = 380.0;
pub const BOARD_CENTER_Y: f32 = -20.0;

// 卡片之间的间距占 cell 的比例。
pub const CARD_GAP_RATIO: f32 = 0.16;

// 翻错牌后停留时间。
pub const PEEK_TIME: f32 = 0.8;
pub const PREVIEW_TIME: f32 = 1.8;
pub const CARD_FLIP_TIME: f32 = 0.18;

// 每种插画对应的中文名称（最多 24 对）。
pub const PAIR_CHARS: [&str; 24] = crate::game::storybook::collection::TOKEN_NAMES;

pub const COLOR_CURSOR: Color = Color::srgb(0.67, 0.22, 0.075);
