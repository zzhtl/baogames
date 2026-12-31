//! 云港护航。玩家在飞艇前方拦截机械蜂，敌人穿过防线会损伤邮件舱。
use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("第一封信", "飞行员小白第一次护航，别让机械蜂靠近邮政飞艇！"),
    ("穿过云层", "机械蜂从高处俯冲而来，跟着它们调整飞行高度。"),
    ("蓝色屏障", "蓝色屏障能挡住机械蜂，等它们靠近再展开。"),
    ("蜂巢上空", "机械蜂装上了护甲，需要连续命中才能击落。"),
    ("风暴前夜", "村里的药箱就在飞艇上，别让蜂后截住它。"),
    ("暮色航线", "夕阳下的灯塔亮了，护送晚班邮件穿过峡谷。"),
    ("远方的家书", "山那边的人还在等信。挡住敌机，再集中火力。"),
    ("落日防线", "蜂群越来越密，抓住空隙向蜂后反击。"),
    ("空中封锁", "最后的中转站被封锁了，保护邮件舱突围。"),
    ("万家灯火", "击退蜂后，把最后一批家书带回云港！"),
];

pub(super) struct Drone {
    pub pos: Vec2,
    pub hp: u8,
}
pub(super) struct Escort {
    pub pos: Vec2,
    pub drones: Vec<Drone>,
    pub shots: Vec<Vec2>,
    pub stingers: Vec<(Vec2, Vec2)>,
    pub volley: u8,
    pub aim: Vec2,
    pub reflect: u8,
    pub impact: Option<(Vec2, u8)>,
    pub boss: Vec2,
    pub hp: u8,
    pub max_hp: u8,
    pub left: u8,
    pub shield: u16,
    pub hurt: u8,
    pub reload: u8,
    pub bank: f32,
    pub chain: u8,
    pub best_chain: u8,
    pub reflected: bool,
    spawn: u16,
}
impl Escort {
    pub fn new(level: u8) -> Self {
        let hp = 10 + level * 2;
        Self {
            pos: Vec2::new(-152., 0.),
            drones: vec![],
            shots: vec![],
            stingers: vec![],
            volley: 72,
            aim: Vec2::ZERO,
            reflect: 0,
            impact: None,
            boss: Vec2::new(259., 0.),
            hp,
            max_hp: hp,
            left: 6 + level,
            shield: 0,
            hurt: 0,
            reload: 0,
            bank: 0.,
            chain: 0,
            best_chain: 0,
            reflected: false,
            spawn: 1,
        }
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let mut sound = None;
        self.reflect = self.reflect.saturating_sub(1);
        self.impact = self
            .impact
            .and_then(|(p, t)| t.checked_sub(1).map(|t| (p, t)));
        self.shield = self.shield.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        self.reload = self.reload.saturating_sub(1);
        let dir = c.direction(self.pos);
        self.bank += (dir.y * 0.23 - self.bank) * 0.18;
        let mut cause = "机械蜂突破防线，靠近飞艇开盾";
        self.pos = (self.pos + dir * 4.6).clamp(Vec2::new(-190., -169.), Vec2::new(140., 167.));
        if c.secondary && self.shield == 0 {
            self.shield = 365;
            sound = Some(SfxKind::Powerup);
        }
        if (c.primary || c.held) && self.reload == 0 {
            self.shots.push(self.pos + Vec2::X * 29.);
            self.reload = 9;
            sound = Some(SfxKind::Shoot);
        }
        self.spawn -= 1;
        if self.left == 0 {
            self.boss.y = (frame as f32 * 0.023).sin() * 122.;
            self.volley -= 1;
            // 射击前锁定一次，玩家可以诱导弹幕偏离航线。
            if self.volley == 36 {
                self.aim = self.pos;
            }
            if self.volley == 0 {
                let dir = (self.aim - self.boss).normalize_or_zero();
                let spread = if self.hp <= self.max_hp / 2 { 2 } else { 1 };
                for i in -spread..=spread {
                    let speed = 2.65 + 0.13 * s.level as f32;
                    self.stingers.push((
                        self.boss,
                        Vec2::from_angle(i as f32 * 0.24).rotate(dir) * speed,
                    ));
                }
                self.volley = 122 - s.level * 4;
                sound = Some(SfxKind::Shoot);
            }
        }
        if self.spawn == 0 {
            let (x, y) = if self.left == 0 {
                (self.boss.x - 50., self.boss.y)
            } else {
                self.left -= 1;
                (354., [-126., 64., -43., 120., 0.][self.left as usize % 5])
            };
            self.drones.push(Drone {
                pos: Vec2::new(x, y),
                hp: 1 + u8::from(s.level >= 4),
            });
            self.spawn = if self.left == 0 {
                98
            } else {
                89 - s.level as u16 * 4
            };
        }
        for d in &mut self.drones {
            if d.pos.x > 0. && s.level >= 2 {
                d.pos.y += (d.pos.x * 0.034).sin() * 0.96;
            }
            d.pos.x -= 1.65 + s.level as f32 * 0.095;
            if d.pos.x < 0. {
                d.pos.y *= 0.985;
            }
        }
        self.stingers.retain_mut(|(p, velocity)| {
            *p += *velocity;
            if p.distance(self.pos) <= if self.shield > 255 { 55. } else { 23. } {
                if self.shield > 342 {
                    self.reflect = 22;
                    self.reflected = true;
                    self.hp = self.hp.saturating_sub(4);
                    s.score += 160;
                    sound = Some(SfxKind::ExplosionBig);
                } else if self.shield <= 255 && self.hurt == 0 {
                    self.hurt = 60;
                    cause = "被蜂刺击中，贴近时开盾反弹";
                    self.chain = 0;
                    s.lives -= 1;
                    sound = Some(SfxKind::Deny);
                }
                return false;
            }
            p.x > -337. && p.x < 354. && p.y.abs() < 202.
        });
        self.shots.retain_mut(|p| {
            p.x += 9.;
            if let Some(d) = self
                .drones
                .iter_mut()
                .find(|d| d.hp > 0 && d.pos.distance(*p) < 29.)
            {
                self.impact = Some((d.pos, 14));
                d.hp -= 1;
                if d.hp == 0 {
                    self.chain = self.chain.saturating_add(1);
                    self.best_chain = self.best_chain.max(self.chain);
                    s.score += 100 + 20 * u32::from((self.chain - 1).min(5));
                    if self.shield <= 255 {
                        self.shield = self.shield.saturating_sub(60);
                    }
                }
                sound = Some(SfxKind::Hit);
                return false;
            }
            if self.left == 0 && self.boss.distance(*p) < 57. {
                self.impact = Some((*p, 10));
                self.hp = self.hp.saturating_sub(1);
                s.score += 30;
                sound = Some(SfxKind::Hit);
                return false;
            }
            p.x < 375.
        });
        self.drones.retain(|d| {
            if d.hp == 0 {
                return false;
            }
            if self.shield > 255 && d.pos.x < -184. {
                s.score += 40;
                return false;
            }
            if d.pos.x < -233. || d.pos.distance(self.pos) < 37. {
                self.chain = 0;
                if self.hurt == 0 && self.shield <= 255 {
                    if d.pos.x >= -233. {
                        cause = "撞上机械蜂，拉开距离再射击";
                    }
                    s.lives -= 1;
                    self.hurt = 60;
                    sound = Some(SfxKind::Deny);
                }
                return false;
            }
            true
        });
        if self.hp == 0 || s.lives <= 0 {
            s.finished = true;
            s.won = s.lives > 0;
            let text = if s.won { "邮件安全送达" } else { cause };
            s.status = format!("{text}  ·  {} 分", s.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn the_shield_reflects_stingers_only_during_the_perfect_window() {
        for (age, reflected) in [(0, true), (40, false), (150, false)] {
            let mut g = Escort::new(8);
            let mut s = session(GameKind::Escort, 8);
            g.left = 0;
            g.shield = 365 - age;
            g.stingers.push((g.pos, Vec2::NEG_X));
            g.step(default(), &mut s, 1);
            assert_eq!(g.hp < g.max_hp, reflected);
            assert_eq!(g.reflected, reflected);
            assert_eq!(s.lives, if age < 110 { 3 } else { 2 });
            assert!(g.stingers.is_empty());
        }
    }

    #[test]
    fn intercept_and_target_the_queen_or_lose_the_airship() {
        for level in 1..=10 {
            for active in [false, true] {
                let mut g = Escort::new(level);
                let mut s = session(GameKind::Escort, level);
                for f in 1..=4000 {
                    let mut input = Controls::default();
                    if active {
                        let y = g
                            .drones
                            .iter()
                            .find(|d| d.pos.x > g.pos.x)
                            .map_or(g.boss.y, |d| d.pos.y);
                        input.movement.y = (y - g.pos.y).signum();
                        input.held = true;
                        input.secondary = g.drones.iter().any(|d| d.pos.x < -82.)
                            || g.stingers.iter().any(|(p, _)| p.distance(g.pos) < 83.);
                    }
                    g.step(input, &mut s, f);
                    if s.finished {
                        break;
                    }
                }
                assert!(
                    s.finished && s.won == active,
                    "第 {level} 关，蜂后体力 {}",
                    g.hp
                );
            }
        }
    }
}
