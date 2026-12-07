//! 儿童数独配色。

use bevy::prelude::Color;

pub const CELL_FILL: Color = Color::srgb(1.0, 0.98, 0.89);
/// 题目给定的格子压暗一档，和自己填的一眼分开。
pub const GIVEN_FILL: Color = Color::srgb(0.86, 0.87, 0.72);
pub const CURSOR_FILL: Color = Color::srgb(0.79, 0.93, 0.87);
pub const CONFLICT_FILL: Color = Color::srgb(1.0, 0.77, 0.68);

/// 格线与宫线。宫线更亮更粗，否则 9×9 在 16 像素格上分不出宫。
pub const CELL_LINE: Color = Color::srgb(0.7, 0.67, 0.52);
pub const BOX_LINE: Color = Color::srgb(0.29, 0.42, 0.32);

pub const GIVEN_TEXT: Color = Color::srgb(0.16, 0.27, 0.24);
pub const FILLED_TEXT: Color = Color::srgb(0.03, 0.41, 0.44);
pub const CONFLICT_TEXT: Color = Color::srgb(0.68, 0.13, 0.1);
pub const CURSOR: Color = Color::srgb(0.05, 0.43, 0.42);
