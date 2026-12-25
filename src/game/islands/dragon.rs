use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("初遇幼龙", "幼龙饿坏了。捡起草莓，送到它身边喂给它。"),
    ("第一口龙息", "伙伴学会了喷火！带它走近木笼，救出同伴。"),
    ("守笼的蝙蝠", "蝙蝠会扑向你。龙息可以同时赶走附近的蝙蝠。"),
    ("双生幼龙", "两只龙宝宝在等你。带齐草莓，再去找绿龙。"),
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
    pub bats: Vec<(f32, Vec2)>,
    pub ally: bool,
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
            bats: (0..level / 3)
                .map(|i| (i as f32 * 2.4, Vec2::ZERO))
                .collect(),
            ally: false,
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
        self.pos = (self.pos + dir * 3.7).clamp(Vec2::new(-302., -167.), Vec2::new(302., 166.));
        self.hurt = self.hurt.saturating_sub(1);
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
        if self.ally && self.breath == 0 && c.secondary {
            self.breath = 74;
            self.center = self.pos;
            let before = self.cages.len();
            self.cages.retain(|p| self.pos.distance(*p) > 105.);
            s.score += (before - self.cages.len()) as u32 * 250;
            sound = Some(SfxKind::Explosion);
        }
        for (phase, p) in &mut self.bats {
            let a = frame as f32 * 0.021 + *phase + s.level as f32;
            *p = Vec2::new(206. * a.sin(), 135. * (a * 1.4).cos());
        }
        if self.breath > 56 {
            self.bats.retain(|(_, p)| self.center.distance(*p) > 105.);
        }
        if self.hurt == 0 && self.bats.iter().any(|(_, p)| self.pos.distance(*p) < 31.) {
            s.lives -= 1;
            self.hurt = 106;
            sound = Some(SfxKind::Hit);
        }
        if s.lives == 0 {
            s.finished = true;
            s.status = "躲开蝙蝠，带上伙伴再来救援".into();
        } else if self.cages.is_empty() && self.pos.distance(EXIT) < 57. {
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
    fn tame_then_rescue_and_return_in_all_valleys() {
        for level in 1..=10 {
            let mut g = Dragon::new(level);
            let mut s = session(GameKind::Dragon, level);
            for frame in 1..1800 {
                let target = if let Some(p) = g.fruit.first() {
                    *p
                } else if !g.ally {
                    NEST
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
                        secondary: g.pos.distance(target) < 90.
                            || g.bats.iter().any(|(_, b)| b.distance(g.pos) < 85.),
                        ..default()
                    },
                    &mut s,
                    frame,
                );
                if s.finished {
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
