//! 两圈山谷赛。方向沿路面切线为正，横向以赛道半宽为单位。
use super::Controls;
use crate::common::audio::SfxKind;
use std::f32::consts::PI;

pub(super) const LAPS: u8 = 2;
pub(super) const PAD_HALF: f32 = 0.28;

pub(super) struct Kart {
    level: u8,
    pub distance: f32,
    pub x: f32,
    pub speed: f32,
    pub steer: f32,
    pub time: f32,
    pub boost: f32,
    pub charge: f32,
    pub drifting: bool,
    pub rivals: [f32; 3],
}

impl Kart {
    pub fn new(level: u8) -> Self {
        Self {
            level,
            distance: 0.,
            x: 0.,
            speed: 0.,
            steer: 0.,
            time: 0.,
            boost: 0.,
            charge: 100.,
            drifting: false,
            rivals: [6., 13., 20.],
        }
    }

    pub fn lap_length(&self) -> f32 {
        480. + 18. * self.level as f32
    }

    pub fn finish(&self) -> f32 {
        self.lap_length() * LAPS as f32
    }

    pub fn lap(&self) -> u8 {
        (1 + (self.distance / self.lap_length()) as u8).min(LAPS)
    }

    pub fn target(&self) -> usize {
        match self.level {
            1..=3 => 3,
            4..=7 => 2,
            _ => 1,
        }
    }

    pub fn target_label(&self) -> &'static str {
        match self.target() {
            1 => "第一名",
            2 => "前两名",
            _ => "前三名",
        }
    }

    pub fn rank(&self) -> usize {
        1 + self.rivals.iter().filter(|&&r| r > self.distance).count()
    }

    pub fn score(&self) -> u32 {
        self.distance as u32
            + (4 - self.rank()) as u32 * 300
            + (900. - 16. * self.time).max(0.) as u32
    }

    // 每圈六个弯，弯前和弯后都留出直道。正值右转，负值左转。
    pub fn turn(&self, at: f32) -> f32 {
        const TURNS: [[f32; 6]; 3] = [
            [1., -1., 1., -1., 1., -1.],
            [-1., 1., 1., -1., -1., 1.],
            [1., 1., -1., 1., -1., -1.],
        ];
        let part = at.rem_euclid(self.lap_length()) * 6. / self.lap_length();
        let sign = TURNS[(self.level as usize - 1) % 3][part as usize % 6];
        let phase = ((part.fract() - 0.18) / 0.7).clamp(0., 1.);
        sign * (phase * PI).sin().max(0.)
    }

    pub fn pads(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        (0..6 * LAPS).map(|i| {
            let at = (i as f32 + 0.28) * self.lap_length() / 6.;
            let x = if i.is_multiple_of(6) {
                0.
            } else {
                -0.52 * self.turn(at).signum()
            };
            (at, x)
        })
    }

    pub fn rival_x(&self, i: usize) -> f32 {
        [-0.56, 0.54, 0.0][i]
            + 0.14 * (self.time * 1.4 + 2. * i as f32).sin()
            + 0.16 * self.turn(self.rivals[i])
    }

    pub fn grass(&self) -> bool {
        self.x.abs() > 0.94
    }

    pub fn step(&mut self, dt: f32, controls: Controls) -> Option<SfxKind> {
        let turn = self.turn(self.distance);
        self.steer = super::approach(self.steer, controls.steer, 6. * dt);
        self.drifting =
            controls.drift && self.steer * turn > 0.1 && !self.grass() && self.speed > 12.;
        let mut sound = None;
        self.boost = (self.boost - dt).max(0.);
        if self.drifting {
            self.charge = (self.charge + dt * 57.).min(100.);
        }
        if controls.secondary && self.charge >= 100. && !self.grass() {
            self.boost += 2.2;
            self.charge = 0.;
            sound = Some(SfxKind::Powerup);
        }
        let (top, acceleration) = if controls.brake {
            (10., 18.)
        } else if self.grass() {
            (11., 18.)
        } else if self.boost > 0. {
            (40., 22.)
        } else {
            (27., 14.)
        };
        self.speed = super::approach(self.speed, top, dt * acceleration);
        let push = (0.95 + 0.042 * self.level as f32) * turn * self.speed / 27.;
        let grip = if self.drifting { 1.95 } else { 1.55 };
        self.x = (self.x + (grip * self.steer - push) * dt).clamp(-1.12, 1.12);

        let before = self.distance;
        self.distance = (before + dt * self.speed).min(self.finish());
        // 冲线后停止计时和对手移动，最后一帧只算到玩家到达的时刻。
        let elapsed = (self.distance - before) / self.speed;
        self.time += elapsed;
        for (i, distance) in self.rivals.iter_mut().enumerate() {
            let cruise = 20.7 + i as f32 * 2.3 + self.level as f32 * 0.48;
            let pace = cruise + 1.5 * (self.time * 0.85 + 2. * i as f32).sin();
            *distance += elapsed * pace.min(4. + 12. * self.time);
        }
        if self
            .pads()
            .any(|(at, x)| before < at && self.distance >= at && (self.x - x).abs() <= PAD_HALF)
        {
            self.boost += 0.85;
            sound = Some(SfxKind::Powerup);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steering_and_boost_can_win_every_track() {
        for level in 1..=10 {
            let mut k = Kart::new(level);
            let mut laps = 1;
            while k.distance < k.finish() {
                let turn = k.turn(k.distance + k.speed * 0.1);
                // 仅用键盘的左、右、松开三种输入。
                let error = turn - k.x * 3.;
                let steer = if error.abs() < 0.17 {
                    0.
                } else {
                    error.signum()
                };
                k.step(
                    1. / 60.,
                    Controls {
                        steer,
                        drift: true,
                        secondary: k.boost <= 0. && k.charge == 100.,
                        ..Default::default()
                    },
                );
                laps = laps.max(k.lap());
                assert!(k.time < 60.);
            }
            assert_eq!(laps, LAPS);
            assert!(k.rank() <= k.target(), "track {level}, rank {}", k.rank());
        }
    }

    #[test]
    fn idle_car_runs_onto_grass_and_loses() {
        for level in 1..=10 {
            let mut k = Kart::new(level);
            while k.distance < k.finish() {
                k.step(1. / 60., Controls::default());
            }
            assert!(k.rank() > k.target(), "track {level}, rank {}", k.rank());
        }
    }

    #[test]
    fn boost_requires_a_full_tank_and_drifting_in_the_turn_refills_it() {
        let mut k = Kart::new(1);
        let boost = Controls {
            secondary: true,
            ..Default::default()
        };
        k.step(1. / 60., boost);
        assert_eq!(k.charge, 0.);
        let remaining = k.boost;
        k.step(1. / 60., boost);
        assert!(k.boost < remaining);
        k.distance = k.lap_length() / 12.;
        k.speed = 27.;
        k.steer = -1.;
        k.step(
            1. / 60.,
            Controls {
                steer: -1.,
                drift: true,
                ..Default::default()
            },
        );
        assert_eq!(k.charge, 0.);
        k.steer = 1.;
        k.step(
            1. / 60.,
            Controls {
                steer: 1.,
                drift: true,
                ..Default::default()
            },
        );
        assert!(k.drifting && k.charge > 0.);
    }

    #[test]
    fn pad_triggers_once_in_its_own_lane() {
        for x in [0., 0.6] {
            let mut k = Kart::new(1);
            k.x = x;
            let first = k.pads().next().unwrap().0;
            k.distance = first - 0.01;
            k.speed = 27.;
            k.step(1. / 60., Controls::default());
            assert_eq!(k.boost > 0., x == 0.);
            let remaining = k.boost;
            k.step(1. / 60., Controls::default());
            assert!(k.boost <= remaining);
        }
    }
}
