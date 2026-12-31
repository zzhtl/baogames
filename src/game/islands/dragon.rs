use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("初遇幼龙", "幼龙饿坏了。捡起草莓，送到它身边喂给它。"),
    ("第一口龙息", "喷火破笼后蝙蝠会追来！带着龙蛋赶回蓝龙身边。"),
    ("守笼的蝙蝠", "蝙蝠会扑向你。丢了龙蛋要回去捡起来。"),
    ("双生幼龙", "带蛋越多走得越慢，分批送回能恢复一点体力。"),
    ("森林回声", "呼救声从树林深处传来，别把龙蛋留在笼里。"),
    ("龙巢之路", "绿龙得吃饱才肯同行。先找草莓，再去山谷深处。"),
    ("巡山队", "蝙蝠绕着笼子巡逻，等它靠近一起喷火。"),
    ("三枚龙蛋", "育龙师留下了三只笼子。带伙伴去找最后一只。"),
    ("山谷的约定", "守护者在等龙蛋回巢。先救出远处的伙伴。"),
    ("驯龙新星", "救出全部龙蛋，和绿龙一起成为山谷的新守护者！"),
];
pub(super) const NEST: Vec2 = Vec2::new(-226., 115.);
pub(super) const EXIT: Vec2 = Vec2::new(257., 120.);
pub(super) struct Dragon {
    pub pos: Vec2,
    pub left: bool,
    pub fruit: Vec<Vec2>,
    pub cages: Vec<Vec2>,
    pub carried: u8,
    pub dropped: Vec<Vec2>,
    pub bats: Vec<(f32, Vec2)>,
    pub ally: bool,
    pub pet: Vec2,
    pub first_rescue: Option<bool>,
    pub rescue: u8,
    pub breath: u8,
    pub center: Vec2,
    pub hurt: u8,
}
impl Dragon {
    pub fn new(level: u8) -> Self {
        let mut fruit = vec![Vec2::new(-157., -105.)];
        if level >= 4 {
            fruit.push(Vec2::new(46., 133.));
        }
        if level >= 8 {
            fruit.push(Vec2::new(-87., 10.));
        }
        let mut cages = vec![Vec2::new(248., -122.)];
        if level >= 4 {
            cages.push(Vec2::new(-37., 33.));
        }
        if level >= 8 {
            cages.push(Vec2::new(-222., -46.));
        }
        Self {
            pos: Vec2::new(-270., -151.),
            left: false,
            fruit,
            cages,
            carried: 0,
            dropped: vec![],
            bats: (0..level / 3)
                .map(|i| (i as f32 * 2.4, Vec2::ZERO))
                .collect(),
            ally: false,
            pet: NEST,
            first_rescue: None,
            rescue: 0,
            breath: 0,
            center: Vec2::ZERO,
            hurt: 0,
        }
    }
    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let mut sound = None;
        let dir = c.direction(self.pos);
        if dir.x != 0. {
            self.left = dir.x < 0.;
        }
        let speed = 3.7 - 0.33 * self.carried as f32;
        self.pos = (self.pos + dir * speed).clamp(Vec2::new(-302., -167.), Vec2::new(302., 166.));
        self.hurt = self.hurt.saturating_sub(1);
        self.rescue = self.rescue.saturating_sub(1);
        if self.ally {
            let follow = self.pos + Vec2::new(if self.left { 55. } else { -55. }, 31.);
            self.pet = self.pet.lerp(
                follow.clamp(Vec2::new(-313., -160.), Vec2::new(313., 169.)),
                0.15,
            );
        }
        self.breath = self.breath.saturating_sub(1);
        if let Some(i) = self.fruit.iter().position(|p| self.pos.distance(*p) < 37.) {
            self.fruit.swap_remove(i);
            s.score += 70;
            sound = Some(SfxKind::Coin);
        }
        if !self.ally
            && self.fruit.is_empty()
            && self.pos.distance(NEST) < 64.
            && (c.held || c.primary)
        {
            self.ally = true;
            sound = Some(SfxKind::Powerup);
        }
        if let Some(i) = self
            .dropped
            .iter()
            .position(|p| self.pos.distance(*p) < 35.)
        {
            self.dropped.swap_remove(i);
            self.carried += 1;
            sound = Some(SfxKind::Coin);
        }
        if self.ally && self.breath == 0 && c.secondary {
            self.breath = 74;
            self.center = self.pos;
            let before = self.cages.len();
            self.cages.retain(|p| self.pos.distance(*p) > 105.);
            let rescued = (before - self.cages.len()) as u8;
            self.carried += rescued;
            self.first_rescue.get_or_insert(rescued > 0);
            if rescued > 0 {
                self.rescue = 33;
            }
            if rescued > 0 && s.level >= 2 {
                // 新一批蝙蝠从对侧洞口追来，给龙息留出恢复时间。
                let x = if self.pos.x < 0. { 271. } else { -271. };
                self.bats.push((frame as f32, Vec2::new(x, 40.)));
            }
            s.score += u32::from(rescued) * 250;
            sound = Some(SfxKind::Explosion);
        }
        for (phase, p) in &mut self.bats {
            let a = frame as f32 * 0.021 + *phase + s.level as f32;
            if self.carried > 0 {
                *p += (self.pos - *p).normalize_or_zero() * (1.68 + s.level as f32 * 0.12);
            } else {
                let patrol = Vec2::new(206. * a.sin(), 135. * (a * 1.4).cos());
                *p = if frame == 1 {
                    patrol
                } else {
                    p.move_towards(patrol, 4.5)
                };
            }
        }
        if self.breath > 56 {
            self.bats.retain(|(_, p)| self.center.distance(*p) > 105.);
        }
        // 离开入口前给玩家一秒观察巡逻路线。
        if frame > 60
            && self.hurt == 0
            && self.bats.iter().any(|(_, p)| self.pos.distance(*p) < 31.)
        {
            if self.carried > 0 {
                self.carried -= 1;
                self.dropped
                    .push(self.pos - self.pos.normalize_or(Vec2::X) * 61.);
            }
            s.lives -= 1;
            self.hurt = 106;
            sound = Some(SfxKind::Hit);
        }
        if s.lives == 0 {
            s.finished = true;
            s.status = if self.ally {
                "蝙蝠靠近时喷火，分批送蛋回血"
            } else {
                "绕开蝙蝠，先收草莓喂龙"
            }
            .into();
        } else if self.carried > 0 && self.pos.distance(EXIT) < 57. {
            self.carried = 0;
            self.breath = 0;
            if !self.cages.is_empty() || !self.dropped.is_empty() {
                s.lives = (s.lives + 1).min(3);
                return Some(SfxKind::Match);
            }
            s.finished = true;
            s.won = true;
            s.score += s.lives as u32 * 100;
            s.status = format!("龙蛋安全回巢   ·   {} 分", s.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};
    #[test]
    fn a_lost_egg_must_be_recovered_before_returning() {
        let mut g = Dragon::new(5);
        let mut s = session(GameKind::Dragon, 5);
        g.ally = true;
        g.cages.clear();
        g.carried = 2;
        g.pos = Vec2::ZERO;
        g.bats = vec![(0., g.pos)];
        g.step(default(), &mut s, 61);
        assert_eq!((g.carried, g.dropped.len()), (1, 1));
        g.pos = EXIT;
        g.step(default(), &mut s, 62);
        assert!(!s.finished);
        g.pos = g.dropped[0];
        g.step(default(), &mut s, 63);
        assert!(g.dropped.is_empty());
        g.pos = EXIT;
        g.step(default(), &mut s, 64);
        assert!(s.won);
    }

    #[test]
    fn tame_then_rescue_and_return_in_all_valleys() {
        for level in 1..=10 {
            let mut g = Dragon::new(level);
            let mut s = session(GameKind::Dragon, level);
            for frame in 1..1800 {
                let target = if let Some(p) = g.fruit.first() {
                    *p
                } else if !g.ally {
                    NEST
                } else if g.carried > 0 && s.lives < 3 {
                    EXIT
                } else if let Some(&p) = g.dropped.first() {
                    p
                } else {
                    g.cages
                        .iter()
                        .min_by(|a, b| g.pos.distance(**a).total_cmp(&g.pos.distance(**b)))
                        .copied()
                        .unwrap_or(EXIT)
                };
                g.step(
                    Controls {
                        target: Some(target),
                        held: true,
                        secondary: g.cages.contains(&target) && g.pos.distance(target) < 90.
                            || g.bats.iter().any(|(_, b)| b.distance(g.pos) < 65.),
                        ..default()
                    },
                    &mut s,
                    frame,
                );
                if s.finished {
                    assert!(frame <= 900, "第 {level} 关用时 {frame} 帧");
                    break;
                }
            }
            assert!(
                s.won && g.ally && g.cages.is_empty(),
                "第 {level} 关 {} 体力 {}，剩余 {} 笼，位置 {}",
                s.status,
                s.lives,
                g.cages.len(),
                g.pos
            );
        }
    }
}
