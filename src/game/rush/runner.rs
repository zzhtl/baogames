//! 栈道上的距离以米为单位，横向坐标 -1、0、1 对应三条跑道。
use super::Controls;
use crate::common::audio::SfxKind;
use rand::{Rng, SeedableRng, rngs::StdRng};

const JUMP: f32 = 1.05;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Obstacle {
    Clear,
    Rock,
    Log,
    Gate,
}

pub(super) struct Row {
    pub at: f32,
    pub lanes: [Obstacle; 3],
}

pub(super) struct Runner {
    pub speed: f32,
    pub distance: f32,
    pub finish: f32,
    pub x: f32,
    lane: i8,
    jump: f32,
    pub slide: f32,
    pub flash: f32,
    pub lives: i32,
    pub stars: u32,
    pub shield: bool,
    pub rows: Vec<Row>,
    pub trail: Vec<(f32, i8)>,
}

impl Runner {
    pub fn new(level: u8) -> Self {
        use Obstacle::*;
        let mut rng = StdRng::seed_from_u64(8600 + level as u64);
        let speed = 8.5 + 0.75 * level as f32;
        // 难度按反应时间递进。即使最后一关，两排之间也够做完一次跳跃和跨两道换位。
        let gap = speed * (3.0 - 0.13 * level as f32);
        let mut rows = Vec::new();
        let mut trail = Vec::new();
        let mut lane = 1;
        let mut at = speed * 3.5;
        for i in 0..(8 + 2 * level) {
            let mut lanes = [Rock; 3];
            match i {
                1 => lanes.fill(Log),
                2 => lanes.fill(Gate),
                _ if i > 2 && rng.gen_bool(0.5) => {
                    lanes.fill(if rng.gen_bool(0.5) { Log } else { Gate });
                }
                _ => {
                    lane = if i == 0 {
                        0
                    } else {
                        (lane + rng.gen_range(1..3)) % 3
                    };
                    lanes[lane] = Clear;
                    if level >= 4 && i > 2 {
                        // 后半程也可以选择跳或滑，给玩家另一条过关路线。
                        lanes[(lane + 1) % 3] = if rng.gen_bool(0.5) { Log } else { Gate };
                    }
                }
            }
            for part in [0.68, 0.46, 0.24] {
                trail.push((at - gap * part, lane as i8 - 1));
            }
            rows.push(Row { at, lanes });
            at += gap;
        }
        // 尾部始终是下一个待判定物体，每次越过一排只结算一次。
        rows.reverse();
        trail.reverse();
        Self {
            speed,
            distance: 0.,
            finish: at.ceil(),
            x: 0.,
            lane: 0,
            jump: 0.,
            slide: 0.,
            flash: 0.,
            lives: 3,
            stars: 0,
            shield: false,
            rows,
            trail,
        }
    }

    pub fn height(&self) -> f32 {
        let phase = self.jump / JUMP;
        4. * phase * (1. - phase)
    }

    pub fn score(&self) -> u32 {
        self.distance as u32
            + 25 * self.stars
            + if self.distance >= self.finish {
                100 * self.lives as u32
            } else {
                0
            }
    }

    pub fn step(&mut self, dt: f32, controls: Controls) -> Option<SfxKind> {
        let mut sound = None;
        self.lane = controls
            .lane
            .unwrap_or(self.lane + controls.change)
            .clamp(-1, 1);
        self.x = super::approach(self.x, self.lane as f32, dt * 5.5);
        self.jump = (self.jump - dt).max(0.);
        self.slide = (self.slide - dt).max(0.);
        self.flash = (self.flash - dt).max(0.);
        if controls.primary && self.jump == 0. {
            self.jump = JUMP;
            self.slide = 0.;
            sound = Some(SfxKind::Jump);
        } else if controls.secondary {
            self.slide = 0.95;
            self.jump = 0.;
            sound = Some(SfxKind::Stomp);
        }

        self.distance = (self.distance + self.speed * dt).min(self.finish);
        while let Some(&(at, lane)) = self.trail.last() {
            if at > self.distance {
                break;
            }
            self.trail.pop();
            if (self.x - lane as f32).abs() < 0.5 {
                self.stars += 1;
                sound = Some(if self.stars.is_multiple_of(10) {
                    self.shield = true;
                    SfxKind::Powerup
                } else {
                    SfxKind::Coin
                });
            }
        }
        if let Some(row) = self.rows.pop_if(|row| row.at <= self.distance) {
            let hit = match row.lanes[(self.x.round() + 1.) as usize] {
                Obstacle::Clear => false,
                Obstacle::Rock => true,
                Obstacle::Log => self.height() < 0.38,
                Obstacle::Gate => self.slide <= 0.,
            };
            if hit {
                if !self.shield {
                    self.lives -= 1;
                }
                self.shield = false;
                self.flash = 0.85;
                sound = Some(SfxKind::Hit);
            }
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trail_can_be_run_without_losing_a_life() {
        for level in 1..=10 {
            let mut runner = Runner::new(level);
            let stars = runner.trail.len() as u32;
            while runner.distance < runner.finish {
                let mut input = Controls::default();
                if let Some(row) = runner.rows.last() {
                    if let Some(i) = row.lanes.iter().position(|&o| o == Obstacle::Clear) {
                        input.change = (i as i8 - 1 - runner.lane).signum();
                    }
                    let seconds = (row.at - runner.distance) / runner.speed;
                    if (0.48..0.5).contains(&seconds) {
                        input.primary = row.lanes == [Obstacle::Log; 3];
                        input.secondary = row.lanes == [Obstacle::Gate; 3];
                    }
                }
                runner.step(1. / 60., input);
                assert_eq!(runner.flash, 0., "level {level} at {}", runner.distance);
            }
            assert_eq!(runner.stars, stars);
            assert!(runner.rows.is_empty());
        }
    }

    #[test]
    fn idle_player_hits_all_three_obstacle_types_once() {
        let mut runner = Runner::new(1);
        for _ in 0..600 {
            runner.step(1. / 60., Controls::default());
        }
        assert_eq!(runner.lives, 0);
        assert_eq!(runner.rows.len(), 7);
    }

    #[test]
    fn tenth_star_blocks_one_hit_only() {
        let mut runner = Runner::new(1);
        runner.trail = vec![(0., 0)];
        runner.stars = 9;
        runner.step(1. / 60., Controls::default());
        assert!(runner.shield);
        for lives in [3, 2] {
            runner.distance = runner.rows.last().unwrap().at - 0.01;
            runner.step(1. / 60., Controls::default());
            assert_eq!(runner.lives, lives);
            assert!(!runner.shield);
        }
    }
}
