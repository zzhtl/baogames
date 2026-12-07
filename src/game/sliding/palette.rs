//! 数字华容道配色。

use bevy::prelude::Color;

pub const BOARD_BACK: Color = Color::srgb(0.23, 0.37, 0.35);
pub const TILE_EDGE: Color = Color::srgb(0.59, 0.38, 0.17);
pub const TILE_FACE: Color = Color::srgb(0.96, 0.77, 0.47);
/// 已经归位的块换成绿色，进度一眼可见。
pub const TILE_DONE_EDGE: Color = Color::srgb(0.25, 0.49, 0.37);
pub const TILE_DONE_FACE: Color = Color::srgb(0.65, 0.84, 0.66);
pub const TILE_TEXT: Color = Color::srgb(0.14, 0.23, 0.2);
