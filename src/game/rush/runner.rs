//! 栈道上的距离以米为单位，横向坐标 -1、0、1 对应三条跑道。
use super::Controls;
use crate::common::audio::SfxKind;
use rand::{Rng, SeedableRng, rngs::StdRng};

const JUMP: f32 = 1.05;
pub(super) const FLIGHT: f32 = 3.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Gift {
    Windmill,
    Butterfly,
    Berry,
}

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
    pub guide: i8,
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
    bonus: u32,
    pub effect: Option<(Gift, f32)>,
    pub gifts: Vec<(f32, i8, Gift)>,
    pub rows: Vec<Row>,
    pub trail: Vec<(f32, i8)>,
}

impl Runner {
    pub fn new(level: u8) -> Self {
        use Obstacle::*;
        let mut rng = StdRng::seed_from_u64(8600 + level as u64);
        let late = level.saturating_sub(10) as f32;
        let speed = 8.5 + 0.75 * level.min(10) as f32 + 0.45 * late;
        let spacing = 3.0 - 0.13 * level.min(10) as f32 - 0.035 * late;
        let mut rows = Vec::new();
        let mut trail = Vec::new();
        let mut gifts = Vec::new();
        let mut lane = if level > 1 && !level.is_multiple_of(2) {
            2
        } else {
            0
        };
        let mut at = 0.;
        for i in 0..(8 + 2 * level) {
            // 后十关有短促的连跳和较长的换道段，最短间隔仍比一次跳跃多 0.2 秒。
            let beat = if level > 10 {
                [0.2, -0.1, -0.1, 0.][i as usize % 4]
            } else {
                0.
            };
            let gap = speed * (spacing + beat);
            at += if i == 0 { speed * 3.5 } else { gap };
            let mut lanes = [Rock; 3];
            match i {
                0 => lanes[lane] = Clear,
                1 | 2 => {
                    let log_first = level <= 3 || level.is_multiple_of(2);
                    lanes.fill(if (i == 1) == log_first { Log } else { Gate });
                }
                _ if level > 10 && i % 3 == 0 => {
                    // 先换道再跳或滑。最后五关只留一条可通过的跑道。
                    lane = (lane + rng.gen_range(1..3)) % 3;
                    let jump = rng.gen_bool(0.5);
                    lanes[lane] = if jump { Log } else { Gate };
                    if level <= 15 {
                        lanes[(lane + 1) % 3] = if jump { Gate } else { Log };
                    }
                }
                _ if rng.gen_bool(0.5) => {
                    lanes.fill(if rng.gen_bool(0.5) { Log } else { Gate });
                }
                _ => {
                    lane = (lane + rng.gen_range(1..3)) % 3;
                    lanes[lane] = Clear;
                    if level >= 4 {
                        // 后半程也可以选择跳或滑，给玩家另一条过关路线。
                        lanes[(lane + 1) % 3] = if rng.gen_bool(0.5) { Log } else { Gate };
                    }
                }
            }
            let guide = lane as i8 - 1;
            let middle = at - gap * 0.46;
            trail.push((at - gap * 0.68, guide));
            if i % 4 == 0 {
                let gift = [Gift::Windmill, Gift::Butterfly, Gift::Berry][i as usize / 4 % 3];
                // 后续关卡把部分道具放在星路旁边，玩家可以绕出去再回来。
                let side = level >= 4 && i > 0 && !(i + level).is_multiple_of(3);
                let x = if side { i8::from(guide == 0) } else { guide };
                gifts.push((middle, x, gift));
                if side {
                    trail.push((middle, guide));
                }
            } else if i % 4 == 1 && lanes == [lanes[0]; 3] {
                for x in -1..=1 {
                    trail.push((middle, x));
                }
            } else {
                trail.push((middle, guide));
            }
            trail.push((at - gap * 0.24, guide));
            rows.push(Row { at, lanes, guide });
        }
        // 尾部始终是下一个待判定物体，每次越过一排只结算一次。
        rows.reverse();
        trail.reverse();
        gifts.reverse();
        Self {
            speed,
            distance: 0.,
            finish: (at + speed * spacing).ceil(),
            x: 0.,
            lane: 0,
            jump: 0.,
            slide: 0.,
            flash: 0.,
            lives: 3,
            stars: 0,
            shield: false,
            bonus: 0,
            effect: None,
            gifts,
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
            + self.bonus
            + if self.distance >= self.finish {
                100 * self.lives as u32
            } else {
                0
            }
    }

    pub fn step(&mut self, dt: f32, controls: Controls) -> Option<SfxKind> {
        let mut sound = None;
        super::tick_effect(&mut self.effect, dt);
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
        if let Some((_, lane, gift)) = self.gifts.pop_if(|g| g.0 <= self.distance)
            && (self.x - lane as f32).abs() < 0.5
        {
            let duration = match gift {
                Gift::Windmill => 5.,
                Gift::Butterfly => FLIGHT,
                Gift::Berry => {
                    self.lives = (self.lives + 1).min(3);
                    self.bonus += 50;
                    1.5
                }
            };
            self.effect = Some((gift, duration));
            sound = Some(SfxKind::Powerup);
        }
        while let Some(&(at, lane)) = self.trail.last() {
            if at > self.distance {
                break;
            }
            self.trail.pop();
            if (self.x - lane as f32).abs() < 0.5
                || matches!(self.effect, Some((Gift::Windmill, _)))
            {
                self.stars += 1;
                sound = Some(if self.stars.is_multiple_of(10) {
                    self.shield = true;
                    SfxKind::Powerup
                } else {
                    SfxKind::Coin
                });
            }
        }
        if let Some(row) = self.rows.pop_if(|row| row.at <= self.distance)
            && !matches!(self.effect, Some((Gift::Butterfly, _)))
        {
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
        for level in 1..=20 {
            let mut runner = Runner::new(level);
            for pair in runner.rows.windows(2) {
                assert!(
                    pair[0].at - pair[1].at > runner.speed * JUMP,
                    "level {level}"
                );
            }
            // 不依赖道具也能全程无伤。并排的奖励星只计引导道上的一颗。
            runner.gifts.clear();
            let stars = runner.trail.chunk_by(|a, b| a.0 == b.0).count() as u32;
            while runner.distance < runner.finish {
                let mut input = Controls::default();
                if let Some(row) = runner.rows.last() {
                    input.change = (row.guide - runner.lane).signum();
                    let seconds = (row.at - runner.distance) / runner.speed;
                    if (0.48..0.5).contains(&seconds) {
                        let obstacle = row.lanes[(row.guide + 1) as usize];
                        input.primary = obstacle == Obstacle::Log;
                        input.secondary = obstacle == Obstacle::Gate;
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
    fn gifts_only_trigger_in_their_lane_and_expire() {
        let mut r = Runner::new(1);
        r.trail = vec![(47., 1), (1., 1), (1., -1), (0., -1)];
        r.gifts = vec![(0.5, 0, Gift::Windmill), (0., 1, Gift::Berry)];
        r.step(1. / 60., Controls::default());
        assert_eq!((r.effect, r.stars), (None, 0));
        for _ in 0..310 {
            r.step(1. / 60., Controls::default());
        }
        assert_eq!(r.stars, 2);
        assert_eq!(r.effect, None);
    }

    #[test]
    fn flight_clears_obstacles_and_berries_restore_at_most_three_lives() {
        let mut r = Runner::new(1);
        r.gifts = vec![(0., 0, Gift::Butterfly)];
        r.shield = true;
        r.distance = r.rows.last().unwrap().at - 0.01;
        r.step(1. / 60., Controls::default());
        assert!(r.shield && r.flash == 0.);
        r.lives = 2;
        for _ in 0..2 {
            r.gifts.push((r.distance, 0, Gift::Berry));
            r.step(1. / 60., Controls::default());
            assert_eq!(r.lives, 3);
        }
        assert_eq!(r.bonus, 100);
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
