use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    (
        "第一次试飞",
        "飞行学校开课了！穿过足够的金环，在终点旗旁降落。",
    ),
    ("云间邮路", "第一封信要送到山谷。跟着金环，留心下面的白云。"),
    ("上升气流", "白云托起滑翔翼，松开爬升键让风送你一程。"),
    ("风暴预警", "雷云挡住了航道。绕开它，或冲刺穿过闪电。"),
    (
        "山脊远航",
        "雨停之前送到山顶。冲刺能提速，也会缩短反应时间。",
    ),
    ("落日信使", "暮色将至，向下俯冲能快速降低高度。"),
    ("候鸟航线", "海鸥带来新的航线，穿过金环去找下一个信箱。"),
    ("云海急送", "最远的村子在云层尽头，留好冲刺躲雷云。"),
    ("逆风返程", "最后一班回程航线，别错过山脚的降落区。"),
    ("群岛飞行员", "穿过最后一列金环，降落在旗旁，领取飞行徽章！"),
];
pub(super) const PILOT_X: f32 = -187.;
pub(super) const LANDING: f32 = -115.;

pub(super) struct Gate {
    pub at: f32,
    pub y: f32,
    pub storm: bool,
}

impl Gate {
    pub fn cloud_y(&self) -> f32 {
        self.y + if self.y >= 0. { -122. } else { 122. }
    }
}

pub(super) struct Glide {
    pub distance: f32,
    pub y: f32,
    pub vy: f32,
    pub gates: Vec<Gate>,
    pub passed: usize,
    pub target: usize,
    pub finish: f32,
    pub dash: u8,
    pub hurt: u8,
    pub lift: u8,
}

impl Glide {
    pub fn new(level: u8) -> Self {
        let n = 7 + level as usize;
        let gates: Vec<_> = (0..n)
            .map(|i| {
                let y = ((i as f32 * 1.74 + level as f32 * 0.64).sin()) * (72. + level as f32 * 5.);
                Gate {
                    at: 380. + i as f32 * (331. - level as f32 * 6.),
                    y,
                    storm: level >= 4 && !(i + level as usize).is_multiple_of(3),
                }
            })
            .collect();
        let finish = gates[n - 1].at + 430.;
        Self {
            distance: 0.,
            y: 0.,
            vy: 0.,
            gates,
            passed: 0,
            target: n - if level < 5 { 3 } else { 2 },
            finish,
            dash: 0,
            hurt: 0,
            lift: 0,
        }
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession) -> Option<SfxKind> {
        let mut sound = None;
        self.dash = self.dash.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        self.lift = self.lift.saturating_sub(1);
        if c.secondary && self.dash == 0 {
            self.dash = 128;
            sound = Some(SfxKind::Powerup);
        }
        let sprint = self.dash > 96;
        let climb = c.held || c.primary || c.movement.y > 0.;
        let force = if climb {
            0.46
        } else if c.movement.y < 0. {
            -0.68
        } else {
            -0.30
        };
        self.vy = (self.vy + force).clamp(-5.4, 5.);
        self.y = (self.y + self.vy).clamp(-176., 167.);
        if self.y == -176. || self.y == 167. {
            self.vy = 0.;
        }
        let prev = self.distance;
        self.distance += if sprint {
            7.
        } else {
            2.95 + 0.15 * s.level as f32
        };
        for gate in &self.gates {
            if prev >= gate.at || self.distance < gate.at {
                continue;
            }
            if (self.y - gate.y).abs() <= 47. {
                self.passed += 1;
                s.score += 150;
                sound = Some(SfxKind::Coin);
            } else if (self.y - gate.cloud_y()).abs() < 45. {
                if gate.storm {
                    if !sprint {
                        s.lives -= 1;
                        self.hurt = 34;
                        sound = Some(SfxKind::Hit);
                    }
                } else {
                    self.vy = 5.;
                    self.lift = 28;
                    sound = Some(SfxKind::Jump);
                }
            }
        }
        if self.distance >= self.finish || s.lives == 0 {
            s.finished = true;
            let result = if s.lives == 0 {
                "遭遇雷暴"
            } else if self.passed < self.target {
                "金环不足"
            } else if (self.y - LANDING).abs() > 56. {
                "错过降落区"
            } else {
                s.won = true;
                s.score += s.lives as u32 * 120;
                "平稳降落"
            };
            s.status = format!("{result}   ·   金环 {} / {}", self.passed, self.target);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn each_flight_can_be_completed_by_controlling_lift() {
        for level in 1..=10 {
            for active in [false, true] {
                let mut g = Glide::new(level);
                let mut s = session(GameKind::Glide, level);
                for _ in 0..2400 {
                    let target = g
                        .gates
                        .iter()
                        .find(|r| r.at > g.distance)
                        .map_or(LANDING, |r| r.y);
                    let climb = target > g.y + g.vy * 7.;
                    g.step(
                        Controls {
                            held: active && climb,
                            ..default()
                        },
                        &mut s,
                    );
                    if s.finished {
                        break;
                    }
                }
                assert!(s.finished && s.won == active, "第 {level} 关 {}", s.status);
            }
        }
    }
    #[test]
    fn rings_alone_do_not_replace_landing() {
        let mut g = Glide::new(3);
        let mut s = session(GameKind::Glide, 3);
        g.passed = g.target;
        g.distance = g.finish - 1.;
        g.step(default(), &mut s);
        assert!(s.finished && !s.won);
    }
}
