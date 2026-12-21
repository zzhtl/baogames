use bevy::prelude::*;
use std::collections::HashSet;

use super::levels::{Cell, MISSIONS, Mission};

use crate::common::settings::{PLAYER_COUNT, PlayerSlot};

#[derive(Clone, Copy, Default)]
struct BMPlayerControls {
    movement: Vec2,
    place_ticks: u8,
    detonate_ticks: u8,
}

#[derive(Resource, Default)]
pub struct BMControls {
    pub destination: Option<Cell>,
    pub route: Vec<Cell>,
    players: [BMPlayerControls; PLAYER_COUNT],
}

impl BMControls {
    pub fn movement(&self, player_id: usize) -> Vec2 {
        self.players[PlayerSlot::from_index(player_id).index()].movement
    }

    pub fn sample(
        &mut self,
        player: PlayerSlot,
        movement: Vec2,
        place_pressed: bool,
        detonate_pressed: bool,
    ) {
        let state = &mut self.players[player.index()];
        state.movement = movement;
        if place_pressed {
            state.place_ticks = state.place_ticks.max(2);
        }
        if detonate_pressed {
            state.detonate_ticks = state.detonate_ticks.max(2);
        }
    }

    pub fn take_place(&mut self, player_id: usize) -> bool {
        let state = &mut self.players[PlayerSlot::from_index(player_id).index()];
        let requested = state.place_ticks > 0;
        state.place_ticks = 0;
        requested
    }

    pub fn take_detonate(&mut self, player_id: usize) -> bool {
        let state = &mut self.players[PlayerSlot::from_index(player_id).index()];
        let requested = state.detonate_ticks > 0;
        state.detonate_ticks = 0;
        requested
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[derive(Resource)]
pub struct BMStage {
    pub level: u8,
    pub time_left: f32,
    pub p1_lives: i32,
    pub p2_lives: i32,
    pub p1_respawn: f32,
    pub p2_respawn: f32,
    pub two_player: bool,
    pub defeated: usize,
    pub lamps: Vec<Vec<Cell>>,
    pub lit: usize,
    pub feedback: String,
    pub feedback_left: f32,
}

impl BMStage {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, MISSIONS.len() as u8);
        let mut lamps = Vec::new();
        for (cell, tile) in MISSIONS[level as usize - 1].cells() {
            if tile.is_ascii_digit() {
                let number = (tile - b'0') as usize;
                if number > lamps.len() {
                    lamps.resize_with(number, Vec::new);
                }
                lamps[number - 1].push(cell);
            }
        }
        Self {
            level,
            time_left: 200.0,
            p1_lives: 3,
            p2_lives: -1,
            p1_respawn: 0.0,
            p2_respawn: 0.0,
            two_player: false,
            defeated: 0,
            lamps,
            lit: 0,
            feedback: String::new(),
            feedback_left: 0.0,
        }
    }

    pub fn mission(&self) -> &'static Mission {
        &MISSIONS[self.level as usize - 1]
    }

    pub fn ready(&self) -> bool {
        self.lit == self.lamps.len() && self.defeated >= self.mission().quota
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.feedback = message.into();
        self.feedback_left = 2.1;
    }

    pub fn hit_lamps(&mut self, flames: &HashSet<Cell>) -> bool {
        let Some(current) = self.lamps.get(self.lit) else {
            return false;
        };
        if current.iter().all(|p| flames.contains(p)) {
            self.lit += 1;
            self.notify(format!("第 {} 组灯亮了！", self.lit));
            true
        } else {
            if current.iter().any(|p| flames.contains(p)) {
                self.notify("只亮了一盏，试试把炸弹放在两盏灯中间");
            } else if self.lamps[self.lit + 1..]
                .iter()
                .flatten()
                .any(|p| flames.contains(p))
            {
                self.notify(format!("先用火焰点亮 {} 号灯", self.lit + 1));
            }
            false
        }
    }

    pub fn hint(&self, revealed: bool) -> String {
        if self.feedback_left > 0.0 {
            return self.feedback.clone();
        }
        if let Some(group) = self.lamps.get(self.lit) {
            return if group.len() == 2 {
                format!("两盏 {} 号灯要用同一次爆炸点亮", self.lit + 1)
            } else {
                format!("按数字顺序，用火焰点亮 {} 号灯", self.lit + 1)
            };
        }
        if !self.ready() {
            return if self.level == 1 {
                "点空地走，点自己放弹，躲开橙圈".into()
            } else {
                format!(
                    "再击退 {} 个对手就能开门",
                    self.mission().quota - self.defeated
                )
            };
        }
        if revealed {
            "门开了，走进拱门就能过关！".into()
        } else {
            "目标完成！炸开带拱门标记的红砖".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_is_edge_triggered_and_consumed_once() {
        let mut controls = BMControls::default();
        controls.sample(PlayerSlot::One, Vec2::X, true, false);
        assert!(controls.take_place(0));
        assert!(!controls.take_place(0));
    }

    #[test]
    fn player_buffers_are_independent() {
        let mut controls = BMControls::default();
        controls.sample(PlayerSlot::Two, Vec2::Y, false, true);
        assert_eq!(controls.movement(0), Vec2::ZERO);
        assert_eq!(controls.movement(1), Vec2::Y);
        assert!(!controls.take_detonate(0));
        assert!(controls.take_detonate(1));
    }
}
