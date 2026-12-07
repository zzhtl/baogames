//! 记忆序列配色：四个音板用经典的绿 / 红 / 黄 / 蓝。
//!
//! 每个音板有"暗"和"亮"两档，亮起时明度拉开一大截 —— 12px 画布上只靠饱和度
//! 区分是看不出来的。

use bevy::prelude::Color;

pub const PAD_DIM: [Color; 4] = [
    Color::srgb(0.12, 0.46, 0.30),
    Color::srgb(0.65, 0.23, 0.23),
    Color::srgb(0.62, 0.41, 0.11),
    Color::srgb(0.16, 0.38, 0.62),
];
pub const PAD_LIT: [Color; 4] = [
    Color::srgb(0.49, 1.0, 0.62),
    Color::srgb(1.0, 0.58, 0.56),
    Color::srgb(1.0, 0.91, 0.38),
    Color::srgb(0.52, 0.81, 1.0),
];
pub const PAD_EDGE: Color = Color::srgb(0.20, 0.25, 0.21);
pub const CORE: Color = Color::srgb(0.21, 0.34, 0.31);
pub const CORE_EDGE: Color = Color::srgb(0.49, 0.41, 0.28);
