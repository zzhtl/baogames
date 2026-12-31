use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("初入庭院", "小黑猫接到师父的密令，取回卷轴后走到拱门。"),
    (
        "旋转灯笼",
        "守卫转身前取走钥匙和密令。拿钥匙还能补充一次隐身。",
    ),
    ("竹影", "藏到灌木里就安全了，灯光照不进叶子。"),
    ("月下双哨", "两盏灯交错巡视，绕行或用隐身术穿过灯光。"),
    ("纸门背后", "偷听到机关的暗号，下一步要把情报送出庭院。"),
    ("急令", "守卫正在集合，抓住灯光转走的时机。"),
    ("三重守卫", "灯光能穿过空地，利用灌木掩护自己。"),
    ("夜巡", "夜深了，卷轴藏在北墙边。带它穿过哨岗。"),
    ("最后的密道", "隐身术只够走一步，留给最危险的路口。"),
    ("月影传人", "把最后一份密令送出山门，完成忍者试炼。"),
];

pub(super) const START: IVec2 = IVec2::new(0, 0);
pub(super) const EXIT: IVec2 = IVec2::new(8, 4);
pub(super) const STEP: f32 = 69.;
pub(super) fn center(p: IVec2) -> Vec2 {
    (p.as_vec2() - Vec2::new(4., 2.)) * STEP
}

pub(super) struct Ninja {
    pub pos: IVec2,
    pub scroll: IVec2,
    pub carrying: bool,
    pub key: Option<IVec2>,
    pub limit: usize,
    pub trail: Option<(IVec2, u8)>,
    pub guards: Vec<IVec2>,
    pub bushes: [IVec2; 3],
    pub turn: usize,
    pub cloak: bool,
    pub used_smoke: bool,
    pub smoke: u8,
    pub hint: &'static str,
}

impl Ninja {
    pub fn new(level: u8) -> Self {
        let n = level as i32;
        let guards = [(2, 1), (6, 3), (4, 2), (7, 1), (1, 3)]
            .into_iter()
            .take(1 + (level as usize - 1) / 2)
            .map(|(x, y)| IVec2::new(x, y))
            .collect();
        Self {
            pos: START,
            scroll: IVec2::new(1 + (n * 3) % 7, 4),
            carrying: false,
            key: (level >= 2).then_some(IVec2::new(8 - n % 4, 0)),
            limit: 36 - level as usize,
            trail: None,
            guards,
            bushes: [IVec2::new(1 + n % 4, 0), IVec2::new(3, 3), IVec2::new(5, 1)],
            turn: 0,
            cloak: false,
            used_smoke: false,
            smoke: if level < 8 { 2 } else { 1 },
            hint: if level >= 2 {
                "钥匙和密令都要拿到"
            } else {
                "避开红格，取卷后去右上角"
            },
        }
    }
    pub fn facing(guard: usize, turn: usize) -> IVec2 {
        let rotation = if guard.is_multiple_of(2) {
            turn
        } else {
            4 - turn % 4
        };
        [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y][(guard + rotation) % 4]
    }

    pub fn lit(&self, p: IVec2) -> bool {
        self.lit_at(p, self.turn)
    }

    pub fn lit_at(&self, p: IVec2, turn: usize) -> bool {
        if self.bushes.contains(&p) {
            return false;
        }
        self.guards.iter().enumerate().any(|(i, &g)| {
            let dir = Self::facing(i, turn);
            (1..=3).any(|d| g + dir * d == p)
        })
    }
    fn valid(&self, p: IVec2) -> bool {
        (0..9).contains(&p.x) && (0..5).contains(&p.y) && !self.guards.contains(&p)
    }
    pub fn step(&mut self, c: Controls, s: &mut GameSession, _frame: u32) -> Option<SfxKind> {
        self.trail = self
            .trail
            .and_then(|(p, t)| t.checked_sub(1).map(|t| (p, t)));
        if c.secondary && self.smoke > 0 {
            self.cloak = !self.cloak;
            self.hint = if self.cloak {
                "下一步可以穿过红格"
            } else {
                "已取消隐身"
            };
            return Some(SfxKind::Powerup);
        }
        let next = if let Some(click) = c.click {
            (click / STEP).round().as_ivec2() + IVec2::new(4, 2)
        } else if c.direction_pressed != IVec2::ZERO || c.primary {
            self.pos + c.direction_pressed
        } else {
            return None;
        };
        if !self.valid(next) || (next - self.pos).abs().element_sum() > 1 {
            return Some(SfxKind::Deny);
        }
        let seen = self.lit(next) && !self.cloak;
        self.turn += 1;
        self.used_smoke |= self.cloak;
        self.smoke -= u8::from(self.cloak);
        self.cloak = false;
        if self.turn == self.limit && (seen || next != EXIT || self.key.is_some() || !self.carrying)
        {
            s.finished = true;
            s.status = "警钟响起，试试走近路或用烟雾穿过灯光".into();
            return Some(SfxKind::Deny);
        }
        if seen {
            s.lives -= 1;
            self.pos = START;
            self.trail = None;
            self.hint = "被发现了！回到入口再试";
            if s.lives == 0 {
                s.finished = true;
                s.status = "灯光转开再行动，灌木可以藏身".into();
            }
            return Some(SfxKind::Hit);
        }
        self.trail = Some((self.pos, 12));
        self.pos = next;
        let found = self.key == Some(next);
        if found {
            self.key = None;
            self.smoke += 1;
        }
        self.carrying |= next == self.scroll;
        self.hint = if found {
            "拿到钥匙，补充一次隐身"
        } else if self.carrying && self.key.is_some() {
            "去下方拿钥匙，再前往拱门"
        } else if self.carrying {
            "拿到密令了，前往右上角"
        } else {
            "避开红格，进入灌木可藏身"
        };
        if self.carrying && self.key.is_none() && next == EXIT {
            s.finished = true;
            s.won = true;
            s.score = 1000u32.saturating_sub(self.turn as u32 * 12) + s.lives as u32 * 100;
            if !self.used_smoke && s.lives == 3 {
                s.score += 250;
            }
            s.status = format!("密令送达  ·  {} 步  ·  {} 分", self.turn, s.score);
        }
        Some(if found { SfxKind::Coin } else { SfxKind::Place })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn a_route_exists_without_smoke_for_every_patrol() {
        for level in 1..=10 {
            let mut g = Ninja::new(level);
            let mut seen = HashSet::new();
            let mut q = VecDeque::from([(START, false, g.key.is_none(), vec![])]);
            let path = loop {
                let (p, carry, key, steps) = q.pop_front().expect("存在不消耗隐身的路线");
                if carry && key && p == EXIT {
                    break steps;
                }
                g.turn = steps.len();
                if !seen.insert((p, carry, key, g.turn % 4)) {
                    continue;
                }
                for delta in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                    let next = p + delta;
                    if g.valid(next) && !g.lit(next) {
                        let mut route = steps.clone();
                        route.push(next);
                        q.push_back((
                            next,
                            carry || next == g.scroll,
                            key || g.key == Some(next),
                            route,
                        ));
                    }
                }
            };
            assert!(
                path.len() <= g.limit,
                "第 {level} 关最短路线 {} 步",
                path.len()
            );
            g.turn = 0;
            let mut s = session(GameKind::Ninja, level);
            for p in path {
                g.step(
                    Controls {
                        click: Some(center(p)),
                        ..default()
                    },
                    &mut s,
                    0,
                );
            }
            assert!(s.won && s.lives == 3);
        }
    }

    #[test]
    fn the_key_and_scroll_are_both_required_before_the_alarm() {
        let mut g = Ninja::new(5);
        let mut s = session(GameKind::Ninja, 5);
        g.carrying = true;
        g.pos = EXIT;
        g.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            1,
        );
        assert!(!s.finished);
        g.turn = g.limit - 1;
        g.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            2,
        );
        assert!(s.finished && !s.won);
    }

    #[test]
    fn invisibility_protects_just_one_step() {
        let mut g = Ninja::new(1);
        let mut s = session(GameKind::Ninja, 1);
        g.pos = IVec2::new(3, 1);
        assert!(g.lit(g.pos));
        g.step(
            Controls {
                secondary: true,
                ..default()
            },
            &mut s,
            1,
        );
        g.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            2,
        );
        assert_eq!((g.smoke, g.cloak, s.lives), (1, false, 3));
    }
}
