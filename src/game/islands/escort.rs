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
    pub boss: Vec2,
    pub hp: u8,
    pub max_hp: u8,
    pub left: u8,
    pub shield: u16,
    pub hurt: u8,
    reload: u8,
    spawn: u16,
}
impl Escort {
    pub fn new(level: u8) -> Self {
        let hp = 10 + level * 2;
        Self {
            pos: Vec2::new(-152., 0.),
            drones: vec![],
            shots: vec![],
            boss: Vec2::new(259., 0.),
            hp,
            max_hp: hp,
            left: 6 + level,
            shield: 0,
            hurt: 0,
            reload: 0,
            spawn: 1,
        }
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let mut sound = None;
        self.shield = self.shield.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        self.reload = self.reload.saturating_sub(1);
        let dir = c.direction(self.pos);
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
            d.pos.x -= 1.65 + s.level as f32 * 0.095;
            if d.pos.x < 0. {
                d.pos.y *= 0.985;
            }
        }
        self.shots.retain_mut(|p| {
            p.x += 9.;
            if let Some(d) = self
                .drones
                .iter_mut()
                .find(|d| d.hp > 0 && d.pos.distance(*p) < 29.)
            {
                d.hp -= 1;
                if d.hp == 0 {
                    s.score += 100;
                }
                sound = Some(SfxKind::Hit);
                return false;
            }
            if self.left == 0 && self.boss.distance(*p) < 57. {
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
                if self.hurt == 0 && self.shield <= 255 {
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
            let text = if s.won {
                "邮件安全送达"
            } else {
                "护航失败，试试提前展开屏障"
            };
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
                        input.secondary = g.drones.iter().any(|d| d.pos.x < -82.);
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
