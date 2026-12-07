//! 连连看配色。

use bevy::prelude::Color;

pub const TILE_EDGE: Color = Color::srgb(0.57, 0.46, 0.29);
pub const TILE_FACE: Color = Color::srgb(0.99, 0.95, 0.84);
pub const TILE_SELECTED: Color = Color::srgb(0.02, 0.44, 0.4);
pub const CURSOR: Color = Color::srgb(0.76, 0.32, 0.12);
pub const PATH: Color = Color::srgb(0.98, 0.75, 0.21);

/// 旧版像素牌的十二个字符和配色。绘本牌使用 tokens 图集。
pub const PATTERN_CHARS: [&str; 12] = [
    "猫", "狗", "兔", "熊", "猪", "羊", "鸭", "蛙", "虾", "蟹", "龟", "蝶",
];

pub const PATTERN_COLORS: [Color; 12] = [
    Color::srgb(0.90, 0.25, 0.32),
    Color::srgb(0.95, 0.52, 0.16),
    Color::srgb(0.85, 0.66, 0.10),
    Color::srgb(0.42, 0.66, 0.18),
    Color::srgb(0.13, 0.66, 0.36),
    Color::srgb(0.11, 0.62, 0.66),
    Color::srgb(0.16, 0.46, 0.88),
    Color::srgb(0.32, 0.32, 0.84),
    Color::srgb(0.56, 0.26, 0.86),
    Color::srgb(0.84, 0.30, 0.70),
    Color::srgb(0.84, 0.20, 0.48),
    Color::srgb(0.48, 0.34, 0.20),
];
