use super::{Controls, GameSession, SfxKind};

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("骑士试炼", "小獾接过银盾，击败守门武士后走到右边的大门。"),
    ("回响大厅", "蓝光快蓄满时举盾，完美反击能打掉三点体力。"),
    ("守卫队长", "蓝光举盾，红光后退！守卫露出破绽时才能伤到他。"),
    ("内城钟声", "钟声惊动了第二队守卫，别急着冲向大门。"),
    ("王城阶梯", "城中居民被困在山后，穿过石门寻找火山通道。"),
    ("火山前哨", "熔岩巨人把守通道。等它出拳前的一刻举盾。"),
    ("赤焰走廊", "盾牌有冷却时间，来不及格挡时可以退后。"),
    ("熔岩之心", "守卫轮流赶来，贴近后出剑，架盾抵挡反击。"),
    ("最后的守门人", "守门人越战越快，看清蓄力提示再行动。"),
    ("银盾归来", "打败巨人，穿过城门，带大家回家！"),
];

pub(super) struct Knight {
    pub x: f32,
    pub enemy: f32,
    pub hp: u8,
    pub max_hp: u8,
    pub left: u8,
    pub sword: u8,
    pub block: u8,
    pub windup: u8,
    pub slam: bool,
    pub parry: u8,
    pub perfect: bool,
    pub precise: bool,
    pub advice: &'static str,
    riposte: bool,
    missed: bool,
    attacks: u8,
    pub stun: u8,
    pub hurt: u8,
}
impl Knight {
    pub fn new(level: u8) -> Self {
        let hp = 4 + level / 2;
        Self {
            x: -202.,
            enemy: 159.,
            hp,
            max_hp: hp,
            left: 1 + level / 4,
            sword: 0,
            block: 0,
            windup: 0,
            slam: false,
            parry: 0,
            perfect: false,
            precise: false,
            advice: "",
            riposte: false,
            missed: false,
            attacks: 0,
            stun: 0,
            hurt: 0,
        }
    }
    pub fn reach(&self) -> f32 {
        if self.slam { 163. } else { 135. }
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession, _frame: u32) -> Option<SfxKind> {
        self.parry = self.parry.saturating_sub(1);
        self.sword = self.sword.saturating_sub(1);
        self.block = self.block.saturating_sub(1);
        if self.stun == 1 && self.riposte {
            self.missed = true;
            self.riposte = false;
        }
        self.stun = self.stun.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        let dx = c
            .target
            .map_or(c.movement.x, |p| ((p.x - self.x) / 8.).clamp(-1., 1.));
        self.x = (self.x + dx * 3.8).clamp(-292., 292.);
        if self.left == 0 {
            if self.x > 243. {
                s.finished = true;
                s.won = true;
                s.score += s.lives as u32 * 180;
                s.status = format!("城门开启  ·  体力 {}  ·  {} 分", s.lives, s.score);
            }
            return None;
        }
        self.x = self.x.min(self.enemy - 72.);
        let mut sound = None;
        if c.secondary && self.block == 0 {
            self.block = 46;
        }
        let gap = self.enemy - self.x;
        if self.stun == 0 {
            if self.windup > 0 {
                self.windup -= 1;
                if self.windup == 0 {
                    if gap > self.reach() {
                        self.stun = if self.slam { 58 } else { 24 };
                        self.block = 0;
                        sound = Some(SfxKind::Jump);
                    } else if !self.slam && self.block > 23 {
                        let perfect = self.block >= 38;
                        self.stun = if perfect { 54 } else { 39 };
                        self.parry = 24;
                        self.perfect = perfect;
                        self.precise |= perfect;
                        self.riposte = true;
                        self.hp = self.hp.saturating_sub(if perfect { 3 } else { 2 });
                        s.score += if perfect { 240 } else { 120 };
                        sound = Some(SfxKind::Powerup);
                    } else {
                        self.x = (self.x - 77.).max(-292.);
                        self.advice = if self.slam {
                            "重砸会破盾，向左退出红区"
                        } else if self.block > 0 {
                            "举盾太早，蓝光快满再挡"
                        } else if self.missed {
                            "错过反击，格挡后靠近挥剑"
                        } else {
                            "蓝光快满时举盾"
                        };
                        self.hurt = 25;
                        self.enemy = (self.enemy + 69.).min(235.);
                        s.lives -= 1;
                        self.stun = 20;
                        sound = Some(SfxKind::Hit);
                    }
                }
            } else if gap > 108. {
                self.enemy -= 1.5 + s.level as f32 * 0.12;
            } else {
                // 红色重砸必须后撤，靠墙时保留普通格挡的解法。
                self.slam = s.level >= 3 && self.attacks % 2 == 1 && self.enemy > -110.;
                self.attacks = self.attacks.wrapping_add(1);
                self.windup = if self.slam {
                    64 - s.level
                } else {
                    49 - s.level
                };
            }
        }
        if (c.held || c.primary) && self.sword == 0 && self.block <= 23 && self.hurt == 0 {
            self.sword = 20;
            if gap <= 127. && (self.stun > 0 || s.level <= 2) {
                self.hp = self.hp.saturating_sub(1);
                self.riposte = false;
                self.missed = false;
                s.score += 60;
                sound = Some(SfxKind::Stomp);
            }
        }
        if self.hp == 0 {
            self.riposte = false;
            self.missed = false;
            self.left -= 1;
            self.windup = 0;
            if self.left > 0 {
                self.hp = self.max_hp;
                self.enemy = 235.;
                self.x = self.x.min(14.);
                self.stun = 0;
                self.slam = false;
                self.parry = 0;
            }
        }
        if s.lives == 0 {
            s.finished = true;
            s.status = self.advice.into();
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn defeat_explains_the_attack_that_landed() {
        for (slam, block, cause) in [(true, 41, "重砸"), (false, 14, "太早"), (false, 0, "举盾")]
        {
            let mut k = Knight::new(7);
            let mut s = session(GameKind::Knight, 7);
            s.lives = 1;
            k.x = 61.;
            k.windup = 1;
            k.slam = slam;
            k.block = block;
            k.step(Default::default(), &mut s, 1);
            assert!(s.finished && s.status.contains(cause), "{}", s.status);
        }
    }

    #[test]
    fn armor_needs_a_parry_and_a_red_slam_needs_distance() {
        let mut k = Knight::new(7);
        let mut s = session(GameKind::Knight, 7);
        k.x = 61.;
        k.step(
            Controls {
                held: true,
                ..Default::default()
            },
            &mut s,
            1,
        );
        assert_eq!(k.hp, k.max_hp);
        k.windup = 1;
        k.step(
            Controls {
                secondary: true,
                ..Default::default()
            },
            &mut s,
            2,
        );
        assert_eq!(k.hp, k.max_hp - 3);
        assert_eq!(s.lives, 3);
        k.stun = 0;
        k.step(Default::default(), &mut s, 3);
        assert!(k.slam);
        k.windup = 1;
        k.step(Default::default(), &mut s, 4);
        assert_eq!(s.lives, 2);
    }

    #[test]
    fn counter_then_walk_through_every_gate() {
        for level in 1..=10 {
            let mut k = Knight::new(level);
            let mut s = session(GameKind::Knight, level);
            for f in 1..1600 {
                k.step(
                    Controls {
                        movement: bevy::prelude::Vec2::X
                            * if k.slam && k.windup > 0 { -1. } else { 1. },
                        held: true,
                        secondary: !k.slam && k.windup == 12,
                        ..Default::default()
                    },
                    &mut s,
                    f,
                );
                if s.finished {
                    break;
                }
            }
            assert!(s.won && k.left == 0 && s.lives == 3, "第 {level} 关");
        }
    }
    #[test]
    fn shields_must_be_timed() {
        let mut k = Knight::new(10);
        let mut s = session(GameKind::Knight, 10);
        k.x = 80.;
        for f in 1..400 {
            k.step(
                Controls {
                    secondary: f == 1,
                    ..Default::default()
                },
                &mut s,
                f,
            );
            if s.finished {
                break;
            }
        }
        assert!(s.finished && !s.won);
    }
}
