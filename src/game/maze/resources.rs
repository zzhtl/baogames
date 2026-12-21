use bevy::prelude::*;

use crate::game::puzzle::grid::GridLayout;

#[derive(Resource)]
pub struct MazeStage {
    pub layout: GridLayout,
    pub cols: i32,
    pub rows: i32,
    /// 行优先，`true` = 墙。
    pub walls: Vec<bool>,
    /// 走过的瓦片，用来画脚印和算回头步。
    pub visited: Vec<bool>,
    pub player: (i32, i32),
    pub start: (i32, i32),
    pub exit: (i32, i32),
    pub key: Option<(i32, i32)>,
    pub has_key: bool,
    pub(super) switches: Vec<super::generator::Switch>,
    pub active: Option<usize>,
    pub destination: Option<(i32, i32)>,
    pub fog_radius: Option<i32>,
    pub steps: u32,
    pub backtracks: u32,
    pub move_cd: f32,
    pub time_left: f32,
    pub message: String,
    pub message_clock: f32,
}

impl MazeStage {
    pub fn is_wall(&self, col: i32, row: i32) -> bool {
        if col < 0 || row < 0 || col >= self.cols || row >= self.rows {
            return true;
        }
        self.walls[(row * self.cols + col) as usize]
    }

    pub fn index(&self, col: i32, row: i32) -> Option<usize> {
        (col >= 0 && row >= 0 && col < self.cols && row < self.rows)
            .then(|| (row * self.cols + col) as usize)
    }

    pub fn locked_gate(&self, pos: (i32, i32)) -> Option<usize> {
        self.switches
            .iter()
            .position(|s| s.barrier == pos)
            .filter(|&i| self.active != Some(i))
    }

    pub fn hint(&self) -> &'static str {
        let target = self.key.filter(|_| !self.has_key).unwrap_or(self.exit);
        let closed = self.switches.iter().enumerate().any(|(i, s)| {
            s.barrier.0.abs_diff(target.0) + s.barrier.1.abs_diff(target.1) == 1
                && self.active != Some(i)
        });
        match (closed, self.exit_open()) {
            (true, _) if self.switches.len() == 1 => "踩蓝色圆钮，打开蓝门",
            (true, false) => "观察钥匙前的门，该踩哪个按钮？",
            (true, true) => "对照出口前的图案开门",
            (false, false) => "去拿金钥匙",
            (false, true) => "走到右下角的拱门",
        }
    }

    /// 出口是否已经打开（不需要钥匙，或者钥匙已到手）。
    pub fn exit_open(&self) -> bool {
        self.key.is_none() || self.has_key
    }

    pub fn is_cleared(&self) -> bool {
        self.player == self.exit && self.exit_open()
    }

    /// 雾视野下这块瓦片是否可见。没开雾时恒为真。
    pub fn is_visible(&self, col: i32, row: i32) -> bool {
        let Some(radius) = self.fog_radius else {
            return true;
        };
        (col - self.player.0).abs().max((row - self.player.1).abs()) <= radius
    }
}
