//! 舒尔特方格配色。

use bevy::prelude::Color;

/// 未点过的格子。
pub const CELL_FILL: Color = Color::srgb(0.99, 0.95, 0.8);
pub const CELL_BORDER: Color = Color::srgb(0.65, 0.47, 0.26);
/// 已点掉的格子：压暗并去掉描边对比，视觉上"塌下去"。
pub const DONE_FILL: Color = Color::srgb(0.82, 0.86, 0.72);
pub const DONE_BORDER: Color = Color::srgb(0.61, 0.67, 0.51);
pub const DONE_TEXT: Color = Color::srgb(0.42, 0.49, 0.39);

/// 单色模式的数字。
pub const NUM_PLAIN: Color = Color::srgb(0.12, 0.25, 0.24);
/// 双色模式的两组数字。刻意选高明度差，12px 点阵下也能一眼分开。
pub const NUM_WARM: Color = Color::srgb(0.69, 0.17, 0.13);
pub const NUM_COOL: Color = Color::srgb(0.1, 0.31, 0.62);

/// 光标框。
pub const CURSOR: Color = Color::srgb(0.06, 0.43, 0.39);
/// 点错时闪一下的格子底色。
pub const WRONG_FLASH: Color = Color::srgb(0.96, 0.65, 0.53);
