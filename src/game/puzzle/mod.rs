//! 益智游戏共用的网格 / 游标 / 输入基元。
//!
//! 八款益智游戏、推箱子和翻翻乐共用固定步输入缓冲。

pub mod controls;
pub mod grid;

pub(super) use controls::{PuzzleControls, puzzle_sample_input};

#[cfg(test)]
mod tests;
