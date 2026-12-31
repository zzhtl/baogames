use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("星塔值夜人", "见习法师的第一夜。上下换路，拦住来袭的蝙蝠。"),
    (
        "飞翼突袭",
        "左右键布雷阵，敌人踏入时电击整条路，消耗 35 法力。",
    ),
    ("石甲来客", "岩石巨人需要多枚火球才能击败，别急着换路。"),
    (
        "寒冰法术",
        "冰封需要 60 法力。趁敌人冻住，用火球打出双倍伤害。",
    ),
    ("谷口告急", "怪物成群赶来，火球只会沿当前路线飞行。"),
    ("断桥守望", "当两路同时告急，试试先用冰封争取时间。"),
    ("星辰之火", "每次命中都能恢复一些法力，别让怪物冲进城。"),
    ("长夜将尽", "蝙蝠躲在巨人身后，击破护甲后继续攻击。"),
    ("最后一堵墙", "三条防线都交给你了，保护城里的居民！"),
    ("黎明之星", "星塔即将苏醒。打赢最后一战，照亮整个山谷。"),
];
pub(super) const RUNE_X: f32 = -78.;
pub(super) const TOWER: f32 = -261.;
pub(super) fn lane_y(lane: u8) -> f32 {
    108. - lane as f32 * 109.
}
pub(super) struct Enemy {
    pub x: f32,
    pub lane: u8,
    pub hp: u8,
    pub giant: bool,
}
pub(super) struct Mage {
    pub lane: u8,
    pub mana: u16,
    pub freeze: u8,
    pub enemies: Vec<Enemy>,
    pub balls: Vec<(f32, u8)>,
    pub left: u8,
    pub reload: u8,
    pub runes: [bool; 3],
    pub blast: Option<(u8, u8)>,
    pub detonated: bool,
    pub hits: u8,
    pub hurt: u8,
    next: u32,
}
impl Mage {
    pub fn new(level: u8) -> Self {
        Self {
            lane: 1,
            mana: 70,
            freeze: 0,
            enemies: vec![],
            balls: vec![],
            left: 7 + level * 2,
            reload: 0,
            runes: [false; 3],
            blast: None,
            detonated: false,
            hits: 0,
            hurt: 0,
            next: 1,
        }
    }
    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let mut sound = None;
        self.lane = (self.lane as i32 - c.direction_pressed.y).clamp(0, 2) as u8;
        if let Some(p) = c.target.or(c.click) {
            self.lane = ((108. - p.y) / 109.).round().clamp(0., 2.) as u8;
        }
        self.blast = self
            .blast
            .and_then(|(lane, t)| t.checked_sub(1).map(|t| (lane, t)));
        self.hurt = self.hurt.saturating_sub(1);
        self.freeze = self.freeze.saturating_sub(1);
        self.reload = self.reload.saturating_sub(1);
        if frame.is_multiple_of(12) {
            self.mana = (self.mana + 1).min(100);
        }
        let rune = &mut self.runes[self.lane as usize];
        if c.direction_pressed.x != 0
            || c.click
                .is_some_and(|p| p.distance(Vec2::new(RUNE_X, lane_y(self.lane))) < 35.)
        {
            if !*rune && self.mana >= 35 {
                *rune = true;
                self.mana -= 35;
                sound = Some(SfxKind::Place);
            } else {
                sound = Some(SfxKind::Deny);
            }
        }
        if c.secondary && self.freeze == 0 && self.mana >= 60 {
            self.freeze = 124;
            self.mana -= 60;
            sound = Some(SfxKind::Powerup);
        }
        if self.left > 0 && frame >= self.next {
            let giant = s.level >= 3 && self.left % 3 == 1;
            let lane = (self.left * 2 + self.left / 4 + s.level) % 3;
            self.enemies.push(Enemy {
                x: 338.,
                lane,
                hp: if giant {
                    4 + s.level / 4
                } else {
                    1 + u8::from(s.level >= 5)
                },
                giant,
            });
            self.left -= 1;
            // 每波先后逼近两到三条路，留出补布法阵的空隙。
            let wave = if s.level >= 5 { 3 } else { 2 };
            self.next = frame
                + if self.left.is_multiple_of(wave) {
                    122 - s.level as u32 * 5
                } else {
                    29 - s.level as u32
                };
        }
        if self.reload == 0 && (c.held || c.primary) {
            self.balls.push((-161., self.lane));
            self.reload = 13;
            sound = Some(SfxKind::Shoot);
        }
        self.balls.retain_mut(|(x, lane)| {
            *x += 9.;
            if let Some(e) = self
                .enemies
                .iter_mut()
                .find(|e| e.hp > 0 && e.lane == *lane && (e.x - *x).abs() < 32.)
            {
                e.hp = e.hp.saturating_sub(if self.freeze > 0 { 2 } else { 1 });
                self.mana = (self.mana + 3).min(100);
                sound = Some(SfxKind::Hit);
                return false;
            }
            *x < 363.
        });
        for (lane, rune) in self.runes.iter_mut().enumerate() {
            if *rune
                && self
                    .enemies
                    .iter()
                    .any(|e| e.hp > 0 && e.lane as usize == lane && (e.x - RUNE_X).abs() < 27.)
            {
                *rune = false;
                self.blast = Some((lane as u8, 26));
                self.detonated = true;
                self.hits = 0;
                for enemy in &mut self.enemies {
                    if enemy.lane as usize == lane && enemy.hp > 0 {
                        self.hits += 1;
                        enemy.hp = enemy.hp.saturating_sub(4);
                    }
                }
                sound = Some(SfxKind::ExplosionBig);
            }
        }
        self.enemies.retain_mut(|e| {
            if e.hp == 0 {
                s.score += if e.giant { 200 } else { 80 };
                return false;
            }
            if self.freeze == 0 {
                e.x -= (if e.giant { 0.82 } else { 1.52 }) + s.level as f32 * 0.085;
            }
            if e.x <= TOWER + 49. {
                s.lives = (s.lives - 1).max(0);
                self.hurt = 30;
                sound = Some(SfxKind::Deny);
                return false;
            }
            true
        });
        if s.lives == 0 || (self.left == 0 && self.enemies.is_empty()) {
            s.finished = true;
            s.won = s.lives > 0;
            let title = if s.won {
                "星塔守住了"
            } else {
                if self.mana >= 60 {
                    "多路告急，及时冰封"
                } else {
                    "优先守住离塔最近的一路"
                }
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
    fn a_rune_is_a_single_use_lane_trap_and_shares_mana_with_freeze() {
        let mut g = Mage::new(4);
        let mut s = session(GameKind::Mage, 4);
        g.step(
            Controls {
                direction_pressed: IVec2::X,
                ..default()
            },
            &mut s,
            1,
        );
        assert!(g.runes[1]);
        assert_eq!(g.mana, 35);
        g.step(
            Controls {
                secondary: true,
                ..default()
            },
            &mut s,
            2,
        );
        assert_eq!(g.freeze, 0);
        for lane in [1, 1, 2] {
            g.enemies.push(Enemy {
                x: RUNE_X,
                lane,
                hp: 2,
                giant: false,
            });
        }
        let in_lane = g.enemies.iter().filter(|e| e.lane == 1).count();
        g.step(default(), &mut s, 3);
        assert!(!g.runes[1]);
        assert!(g.detonated);
        assert_eq!(g.hits as usize, in_lane);
        assert_eq!(g.enemies.iter().filter(|e| e.x <= RUNE_X).count(), 1);
    }

    #[test]
    fn aim_at_nearest_threat_and_freeze_waves_on_every_level() {
        for level in 1..=10 {
            let mut g = Mage::new(level);
            let mut s = session(GameKind::Mage, level);
            for f in 1..=3600 {
                let lane = g
                    .enemies
                    .iter()
                    .min_by(|a, b| a.x.total_cmp(&b.x))
                    .map_or(g.lane, |e| e.lane);
                let mut input = Controls {
                    held: true,
                    secondary: g.enemies.len() >= 3,
                    ..Default::default()
                };
                input.direction_pressed.y = (g.lane as i32 - lane as i32).signum();
                g.step(input, &mut s, f);
                if s.finished {
                    break;
                }
            }
            assert!(s.won, "第 {level} 关");
        }
    }
}
