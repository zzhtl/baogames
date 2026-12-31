//! 浮岛拳王。位置取脚底中心，只有下落穿过平台上沿时才着地。
use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("山脚的挑战书", "雪狼送来挑战书。把它打出擂台，拿到登山令！"),
    ("红叶道场", "对手越挨打就飞得越远，试试追上去再补一拳。"),
    ("石阶试炼", "雪狼多了一次返场机会。留好第二跳回擂台。"),
    ("两重云", "踩上高台躲开拳头，按住下键可以跳下浮台。"),
    (
        "窄桥相逢",
        "雪狼受伤后会披甲。用空中拳，或等蓝圈出现再跳起反击。",
    ),
    ("南峰擂主", "雪狼加快了脚步。看到它蓄力，跳到背后出拳。"),
    ("悬空练习场", "两侧浮台升高了，在空中再跳一次就能登顶。"),
    ("云间半决赛", "雪狼要守擂三次。追击时别忘了脚下的边缘。"),
    ("风口", "风把石台吹散了。骑着上升气流打出空中连击。"),
    ("山巅金手套", "最后一场擂台赛！让山谷看见你的金手套。"),
];
pub(super) const LIMIT: u32 = 75 * 60;

#[derive(Clone, Copy)]
pub(super) struct Fighter {
    pub pos: Vec2,
    pub speed: Vec2,
    pub lives: u8,
    pub damage: u16,
    pub fist: u8,
    pub stunned: u8,
    pub face: f32,
    pub jumps: u8,
}

impl Fighter {
    fn new(side: f32, lives: u8) -> Self {
        Self {
            pos: Vec2::new(side * 154., -126.),
            speed: Vec2::ZERO,
            lives,
            damage: 0,
            fist: 0,
            stunned: 0,
            face: -side,
            jumps: 0,
        }
    }

    fn move_body(&mut self, dx: f32, jump: bool, drop: bool, platforms: &[(f32, f32, f32)]) {
        self.fist = self.fist.saturating_sub(1);
        if self.stunned > 0 {
            self.stunned -= 1;
            self.speed.x *= 0.98;
        } else {
            self.speed.x = dx;
            if jump && self.jumps < 2 {
                self.jumps += 1;
                self.speed.y = 10.4;
            }
        }
        let from = self.pos.y;
        self.speed.y -= 0.48;
        self.pos += self.speed;
        if self.pos.y > 119. {
            self.pos.y = 119.;
            self.speed.y = 0.;
        }
        for (i, &(x, y, half)) in platforms.iter().enumerate() {
            if i > 0 && drop {
                continue;
            }
            if self.pos.y <= y && y <= from && (self.pos.x - x).abs() <= half {
                self.pos.y = y;
                self.speed.y = 0.;
                self.jumps = 0;
            }
        }
    }

    fn out(&self) -> bool {
        self.pos.y < -213. || self.pos.x.abs() > 357.
    }

    fn hit(&mut self, other: Self, attack: bool, windup: u8) -> bool {
        if self.stunned > 0 {
            return false;
        }
        let delta = other.pos - self.pos;
        if self.fist == 0 {
            self.face = if delta.x < 0. { -1. } else { 1. };
            if attack {
                self.fist = 20 + windup;
            }
        }
        self.fist == 20 && (-12.0..=83.).contains(&(delta.x * self.face)) && delta.y.abs() < 62.
    }

    fn launch(&mut self, dx: f32, force: u16) {
        self.damage += force;
        self.fist = 0;
        self.stunned = 11 + (self.damage / 4).min(26) as u8;
        self.speed = Vec2::new(
            dx * (4. + self.damage as f32 * 0.085),
            4. + self.damage as f32 * 0.045,
        );
    }
}

pub(super) struct Brawl {
    pub fighters: [Fighter; 2],
    pub platforms: [(f32, f32, f32); 3],
    pub reset: u8,
    pub combo: u8,
    pub impact: u8,
    pub contact: Vec2,
    pub finisher: bool,
    pub finished_combo: bool,
    armored: bool,
}

impl Brawl {
    pub fn new(level: u8) -> Self {
        let side = 110. + f32::from(level % 4) * 16.;
        let y = if level < 7 { -40. } else { 7. };
        Self {
            fighters: [
                Fighter::new(-1., 3),
                Fighter::new(
                    1.,
                    if level < 3 {
                        1
                    } else if level < 8 {
                        2
                    } else {
                        3
                    },
                ),
            ],
            platforms: [
                (0., -126., 294. - level as f32 * 7.),
                (-side, y, 71.),
                (side, y, 71.),
            ],
            reset: 0,
            combo: 0,
            impact: 0,
            contact: Vec2::ZERO,
            finisher: false,
            finished_combo: false,
            armored: level >= 5,
        }
    }

    pub fn guarding(&self) -> bool {
        let wolf = self.fighters[1];
        self.armored && wolf.damage >= 36 && wolf.stunned == 0
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let guarding = self.guarding();
        let [hero, wolf] = &mut self.fighters;
        let mut sound = None;
        self.impact = self.impact.saturating_sub(1);
        if self.reset > 0 {
            self.reset -= 1;
        } else if self.impact <= 18 {
            // 终结拳命中后停顿四帧，倒计时照常走。
            let dx = c
                .target
                .map_or(c.movement.x, |p| ((p.x - hero.pos.x) / 12.).clamp(-1., 1.));
            // 在蓄力末段迎击，保留两次返场跳跃。太早按仍是普通跳。
            let parry = c.secondary
                && hero.stunned == 0
                && (21..=30).contains(&wolf.fist)
                && hero.pos.distance(wolf.pos) < 96.;
            hero.move_body(
                4.3 * dx,
                c.secondary && !parry,
                c.movement.y < 0.,
                &self.platforms,
            );
            let delta = hero.pos - wolf.pos;
            let off = wolf.pos.x.abs() > self.platforms[0].2;
            let direction = if off {
                -wolf.pos.x.signum()
            } else if delta.x.abs() > 46. {
                delta.x.signum()
            } else {
                0.
            };
            let leap = (delta.y > 67. || (off && s.level >= 4)) && wolf.speed.y <= 0.;
            wolf.move_body(
                direction * (1.35 + s.level as f32 * 0.18),
                leap,
                delta.y < -65.,
                &self.platforms,
            );
            let punch = hero.hit(*wolf, c.primary || c.held, 4);
            let counter = wolf.hit(*hero, delta.x.abs() < 76., 25 - s.level);
            if parry || punch && (!guarding || hero.jumps > 0) {
                self.combo += 1;
                let finisher = parry || self.combo == 3;
                if finisher {
                    self.combo = 0;
                }
                self.contact = wolf.pos + Vec2::Y * 38.;
                self.impact = if finisher { 23 } else { 14 };
                self.finisher = finisher;
                self.finished_combo |= finisher;
                let force = if finisher {
                    38
                } else if hero.jumps > 0 {
                    26
                } else {
                    18
                };
                wolf.launch(if parry { -wolf.face } else { hero.face }, force);
                s.score += if finisher { 150 } else { 60 };
                sound = Some(if finisher {
                    SfxKind::ExplosionBig
                } else {
                    SfxKind::Hit
                });
            } else if counter {
                self.combo = 0;
                self.impact = 14;
                self.finisher = false;
                self.contact = hero.pos + Vec2::Y * 38.;
                hero.launch(wolf.face, 12 + s.level as u16);
                sound = Some(SfxKind::Stomp);
            }
            if hero.out() || wolf.out() {
                if hero.out() {
                    hero.lives -= 1;
                }
                if wolf.out() {
                    wolf.lives -= 1;
                    s.score += 300;
                }
                if hero.lives > 0 && wolf.lives > 0 {
                    *hero = Fighter::new(-1., hero.lives);
                    *wolf = Fighter::new(1., wolf.lives);
                    self.reset = 36;
                    self.combo = 0;
                    sound = Some(SfxKind::Powerup);
                }
            }
        }
        s.lives = hero.lives as i32;
        if hero.lives == 0 || wolf.lives == 0 || frame >= LIMIT {
            s.finished = true;
            s.won = hero.lives > 0 && wolf.lives == 0;
            let title = if s.won && s.level == 10 {
                "摘下金手套"
            } else if s.won {
                "守擂成功"
            } else if frame >= LIMIT {
                "超时，连打三拳击飞对手"
            } else {
                "试试二段跳回场"
            };
            s.status = format!("{title}  ·  {} 分", s.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn double_jump_stops_at_two_and_landing_restores_it() {
        let mut f = Fighter::new(-1., 2);
        let floor = [(0., -126., 200.)];
        for _ in 0..3 {
            f.move_body(0., true, false, &floor);
        }
        assert_eq!(f.jumps, 2);
        assert!(f.speed.y < 9.8);
        for _ in 0..60 {
            f.move_body(0., false, false, &floor);
        }
        assert_eq!((f.jumps, f.pos.y), (0, -126.));
    }

    #[test]
    fn the_wolfs_guard_denies_ground_spam_but_air_punches_break_through() {
        for jumping in [false, true] {
            let mut g = Brawl::new(8);
            let mut s = session(GameKind::Brawl, 8);
            g.fighters[0].pos.x = 90.;
            g.fighters[0].fist = 21;
            g.fighters[1].damage = 36;
            g.step(
                Controls {
                    secondary: jumping,
                    ..default()
                },
                &mut s,
                1,
            );
            assert_eq!(g.fighters[1].damage > 36, jumping);
            assert_eq!(g.guarding(), !jumping);
        }
    }

    #[test]
    fn timed_jump_counters_a_punch_and_spends_no_air_jump() {
        let mut g = Brawl::new(4);
        let mut s = session(GameKind::Brawl, 4);
        g.fighters[0].pos.x = 90.;
        g.fighters[1].fist = 24;
        g.step(
            Controls {
                secondary: true,
                ..default()
            },
            &mut s,
            1,
        );
        assert_eq!(g.fighters[0].jumps, 0);
        assert!(g.fighters[1].damage > 22);
        assert_eq!(s.score, 150);
    }

    #[test]
    fn pressure_wins_all_stages_and_waiting_does_not() {
        for level in 1..=10 {
            for active in [true, false] {
                let mut g = Brawl::new(level);
                let mut s = session(GameKind::Brawl, level);
                for frame in 1..=LIMIT {
                    let [a, b] = g.fighters;
                    let mut c = Controls::default();
                    let d = b.pos - a.pos;
                    if active {
                        if d.x.abs() > 49.
                            && (a.pos.x.abs() < g.platforms[0].2 - 12. || d.x * a.pos.x < 0.)
                        {
                            c.movement.x = d.x.signum();
                        }
                        c.primary = d.x.abs() < 82. && d.y.abs() < 62.;
                        c.secondary = d.y > 68. && a.speed.y <= 0.
                            || g.guarding() && (21..=30).contains(&b.fist);
                        if d.y < -68. {
                            c.movement.y = -1.;
                        }
                    }
                    g.step(c, &mut s, frame);
                    if s.finished {
                        break;
                    }
                }
                assert!(s.finished);
                assert_eq!(s.won, active, "level {level} {}", s.status);
            }
        }
    }
}
