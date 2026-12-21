use bevy::prelude::*;
use rand::Rng;
use rand::seq::SliceRandom;

use super::constants::{Shift, grid_for, patterns_for};
use crate::game::model::AgeTier;
use crate::game::puzzle::grid::{GridCursor, GridLayout};

#[derive(Resource)]
pub struct LinkupStage {
    pub layout: GridLayout,
    pub cols: i32,
    pub rows: i32,
    /// 行优先，`None` 表示已经消掉。
    pub tiles: Vec<Option<u8>>,
    pub shifts: &'static [Shift],
    pub cursor: GridCursor,
    /// 已选中的第一张牌。
    pub selected: Option<(i32, i32)>,
    /// 刚配对成功的连线折点，配合 `path_clock` 短暂显示。
    pub path: Vec<(i32, i32)>,
    pub path_clock: f32,
    pub pairs_left: usize,
    pub streak: u32,
    pub best_streak: u32,
    pub shuffles: u32,
    pub time_left: f32,
    pub message: String,
    pub message_clock: f32,
}

impl LinkupStage {
    pub fn next_shift(&self) -> Shift {
        let cleared = self.tiles.len() / 2 - self.pairs_left;
        self.shifts[cleared % self.shifts.len()]
    }

    pub fn tile_at(&self, col: i32, row: i32) -> Option<u8> {
        self.index(col, row).and_then(|index| self.tiles[index])
    }

    pub fn index(&self, col: i32, row: i32) -> Option<usize> {
        (col >= 0 && row >= 0 && col < self.cols && row < self.rows)
            .then(|| (row * self.cols + col) as usize)
    }

    pub fn is_cleared(&self) -> bool {
        self.tiles.iter().all(|tile| tile.is_none())
    }
}

/// 生成一张成对的盘面：每种图案都是偶数张，位置随机。
pub fn build_tiles<R: Rng + ?Sized>(cols: i32, rows: i32, patterns: usize, rng: &mut R) -> Vec<Option<u8>> {
    let cells = (cols * rows) as usize;
    let pairs = cells / 2;
    let patterns = patterns.clamp(1, pairs);
    let mut deck: Vec<Option<u8>> = (0..pairs)
        .flat_map(|pair| {
            let pattern = (pair % patterns) as u8;
            [Some(pattern), Some(pattern)]
        })
        .collect();
    // 格数是奇数时补一个空格，保证长度对得上（现有关卡都是偶数，这里只是兜底）。
    deck.resize(cells, None);
    deck.shuffle(rng);
    deck
}

pub fn opening(level: u8, age: AgeTier, rng: &mut impl Rng) -> Vec<Option<u8>> {
    let (w, h) = grid_for(level, age);
    let patterns = patterns_for(level, age);
    if level <= 2 {
        let mut tiles = build_tiles(w, h, patterns, rng);
        super::link::ensure_move(&mut tiles, w, h);
        return tiles;
    }
    // 两副各自成对的图案，先按列交错，到第六关再像棋盘黑白格一样交错。
    // 每副牌都占偶数格。打乱图案编号，避免记住固定位置。
    let mut ids: Vec<_> = (0..patterns as u8).collect();
    ids.shuffle(rng);
    let split = patterns / 2;
    let mut a = build_tiles(w, h / 2, split, rng).into_iter().flatten();
    let mut b = build_tiles(w, h / 2, patterns - split, rng)
        .into_iter()
        .flatten();
    let mut tiles = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let offset = if level < 6 { 0 } else { y };
            let index = if (x + offset) % 2 == 0 {
                a.next().expect("偶数格牌组已配平") as usize
            } else {
                split + b.next().expect("奇数格牌组已配平") as usize
            };
            tiles.push(Some(ids[index]));
        }
    }
    // 首行第 1、3 格属于同一副牌，可从外沿绕过中间的牌。
    if !super::link::has_any_move(&tiles, w, h) {
        let twin = (1..tiles.len())
            .find(|&i| tiles[i] == tiles[0])
            .expect("图案成对");
        tiles.swap(2, twin);
    }
    tiles
}
