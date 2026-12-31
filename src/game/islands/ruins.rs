use super::{Controls, GameSession, SfxKind, point, walk};
use bevy::prelude::*;

// S 起点，E 拱门，数字是风铃顺序，# 石柱，* 地火，g 雾灵，B 雾王。
const MAPS: [[&[u8; 9]; 5]; 10] = [
    [
        b"......2..",
        b"..#...#..",
        b"S..1....E",
        b"..#...#..",
        b".....g...",
    ],
    [
        b"1...#...E",
        b"..#...#..",
        b"..#.g.#..",
        b"..#...#..",
        b"S...#..2.",
    ],
    [
        b"S..#....3",
        b".#.#.g.#.",
        b".#..2..#.",
        b".#.g.#.#.",
        b"1....#..E",
    ],
    [
        b"1...#...2",
        b"##..*..##",
        b"...gSg...",
        b".##...##.",
        b"3...*...E",
    ],
    [
        b"2...g...E",
        b".###.###.",
        b"...*.3...",
        b".#.#.#.#.",
        b"S#1..g..*",
    ],
    [
        b"...1#3...",
        b".#g.#..#.",
        b"S#.*2*.#E",
        b".#..#.g#.",
        b"..g.#..4.",
    ],
    [
        b"3..#E#..1",
        b".#.*.*.#.",
        b".#g.S.g#.",
        b".#.#.#.#.",
        b"2..g*...4",
    ],
    [
        b"S.#.2.#.4",
        b"....#...g",
        b"#*#g#.#*#",
        b"g...#....",
        b"3.#.1.#.E",
    ],
    [
        b"1...g...3",
        b".###*###.",
        b".2g.E.g4.",
        b".#*#.#*#.",
        b"5..gS....",
    ],
    [
        b"3...E...2",
        b".#*...*#.",
        b"..g.B.g..",
        b".#*.5.*#.",
        b"1...S...4",
    ],
];

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("风睡着了", "山谷一夜无风。小铃鼠提起剑，去唤醒两口古铃。"),
    ("苔石回廊", "古铃唤醒了紫盾守卫！冲刺击穿紫盾才能开门。"),
    ("岔路的回声", "雾灵偷走了回声，穿过石廊把三段铃声接起来。"),
    ("醒来的地火", "铃声惊醒了地火。红圈冒火时，冲刺可以穿过去。"),
    ("旧地图", "雾王开始追踪你。红圈缩小时尽快离开。"),
    ("双塔", "两座石塔分开了风。让四口铃在塔间接力。"),
    ("旋风庭院", "风在庭院里打转。跟紧金色的编号，别被雾困住。"),
    ("穿雾", "雾里传来求救声，沿着交错的铃声找到出口。"),
    ("风眼", "被困的风就在中央。敲齐五口铃，让它冲开石门。"),
    ("最后一声", "雾王守着最后一道门。敲齐五口铃，再打散雾王。"),
];

pub(super) struct Ghost {
    pub pos: Vec2,
    pub hp: u8,
    pub boss: bool,
    pub ward: bool,
    pub stun: u8,
}

pub(super) struct Ruins {
    pub pos: Vec2,
    pub facing: Vec2,
    pub gate: Vec2,
    pub pillars: Vec<Vec2>,
    pub bells: Vec<Vec2>,
    pub rung: usize,
    pub ghosts: Vec<Ghost>,
    pub vents: Vec<Vec2>,
    pub swing: u8,
    pub dash: u8,
    pub hurt: u8,
    pub stride: f32,
    pub echo: u8,
    pub chain_time: u16,
    pub chained: bool,
    pub curse: Option<(Vec2, u8)>,
}

impl Ruins {
    pub fn new(level: u8) -> Self {
        let mut game = Self {
            pos: Vec2::ZERO,
            facing: Vec2::X,
            gate: Vec2::ZERO,
            pillars: vec![],
            bells: vec![],
            ghosts: vec![],
            vents: vec![],
            rung: 0,
            swing: 0,
            dash: 0,
            hurt: 0,
            stride: 0.,
            echo: 0,
            chain_time: 0,
            chained: false,
            curse: None,
        };
        for (y, row) in MAPS[level as usize - 1].iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                let p = point(x, y);
                match cell {
                    b'S' => game.pos = p,
                    b'E' => game.gate = p,
                    b'#' => game.pillars.push(p),
                    b'*' => game.vents.push(p),
                    b'1'..=b'5' => {
                        let n = (cell - b'0') as usize;
                        if n > game.bells.len() {
                            game.bells.resize(n, Vec2::ZERO);
                        }
                        game.bells[n - 1] = p;
                    }
                    b'g' | b'B' => game.ghosts.push(Ghost {
                        pos: p,
                        hp: if cell == b'B' { 5 } else { 1 },
                        boss: cell == b'B',
                        ward: false,
                        stun: 0,
                    }),
                    _ => {}
                }
            }
        }
        game
    }

    pub fn open(&self) -> bool {
        self.rung == self.bells.len() && !self.ghosts.iter().any(|g| g.boss || g.ward)
    }

    pub fn fire_phase(frame: u32, index: usize) -> u32 {
        (frame + index as u32 * 46) % 156
    }

    pub fn step(
        &mut self,
        input: Controls,
        session: &mut GameSession,
        frame: u32,
    ) -> Option<SfxKind> {
        let mut sound = None;
        self.echo = self.echo.saturating_sub(1);
        self.chain_time = self.chain_time.saturating_sub(1);
        self.curse = self
            .curse
            .and_then(|(p, t)| t.checked_sub(1).map(|t| (p, t)));
        if session.level >= 5 && frame.is_multiple_of(142) && !self.open() {
            self.curse = Some((self.pos, 64));
        }
        self.swing = self.swing.saturating_sub(1);
        self.dash = self.dash.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        let dir = input.direction(self.pos);
        if self.dash <= 50 && dir != Vec2::ZERO {
            self.facing = dir;
        }
        if self.dash == 0 && input.secondary {
            self.dash = 60;
            sound = Some(SfxKind::Jump);
        }
        let dashing = self.dash > 50;
        let delta = if dashing { self.facing * 9. } else { dir * 3.2 };
        walk(&mut self.pos, delta, &self.pillars);
        self.stride += delta.length() * 0.12;

        if self.swing == 0 && (input.primary || input.held) {
            self.swing = 22;
            if let Some(bell) = self.bells.get(self.rung)
                && bell.distance(self.pos) <= 61.
            {
                self.rung += 1;
                self.echo = 32;
                if self.chain_time > 0 {
                    self.chained = true;
                    session.score += 120;
                }
                self.chain_time = if self.rung < self.bells.len() { 301 } else { 0 };
                self.dash = 0;
                if session.level >= 2 && (self.rung == 1 || session.level >= 6 && self.rung == 3) {
                    self.ghosts.push(Ghost {
                        pos: self.gate,
                        hp: 1,
                        boss: false,
                        ward: true,
                        stun: 0,
                    });
                }
                session.score += 200;
                sound = Some(SfxKind::Coin);
            }
        }
        if dashing {
            let before = self.ghosts.len();
            self.ghosts.retain(|g| {
                if g.ward && self.pos.distance(g.pos) < 67. {
                    session.score += 240;
                    sound = Some(SfxKind::Explosion);
                    false
                } else {
                    true
                }
            });
            if self.ghosts.len() < before {
                self.dash = 0;
            }
        }
        // 剑光扫过期间都能打中迎面而来的雾灵，同一剑只扣一次体力。
        if self.swing >= 14 {
            for g in &mut self.ghosts {
                if !g.ward && g.stun == 0 && g.pos.distance(self.pos) <= 67. {
                    g.hp -= 1;
                    g.stun = 16;
                    g.pos += (g.pos - self.pos).normalize_or_zero() * 28.;
                    session.score += 50;
                    sound.get_or_insert(SfxKind::Hit);
                }
            }
            self.ghosts.retain(|g| g.hp > 0);
        }

        // 雾灵可以穿过石柱。地火先亮预警圈，最后 48 帧才造成伤害。
        let mut hit = self
            .vents
            .iter()
            .enumerate()
            .any(|(i, p)| Self::fire_phase(frame, i) >= 108 && self.pos.distance(*p) < 29.);
        let fire = hit;
        let cursed = self
            .curse
            .is_some_and(|(p, t)| t <= 12 && p.distance(self.pos) < 55.);
        hit |= cursed;
        for ghost in &mut self.ghosts {
            if ghost.stun > 0 {
                ghost.stun -= 1;
                continue;
            }
            let speed = if ghost.ward {
                0.92
            } else {
                0.56 + 0.09 * session.level as f32
            };
            ghost.pos += (self.pos - ghost.pos).normalize_or_zero() * speed;
            hit |= ghost.pos.distance(self.pos) < if ghost.boss { 36. } else { 24. };
        }
        if hit && self.hurt == 0 && !dashing {
            session.lives -= 1;
            self.hurt = 75;
            sound = Some(SfxKind::Deny);
        }
        if session.lives == 0 {
            session.finished = true;
            session.status = if fire {
                "地火喷发，等火熄灭再通过"
            } else if cursed {
                "红圈锁定，冲刺离开圆心"
            } else {
                "雾灵近身，挥剑或冲刺破盾"
            }
            .into();
        } else if self.open() && self.pos.distance(self.gate) < 33. {
            session.finished = true;
            session.won = true;
            session.score += session.lives as u32 * 100 + 600u32.saturating_sub(frame / 3);
            let story = if session.level == 10 {
                "风又吹回了山谷"
            } else {
                "石门开启"
            };
            session.status = format!("{story}  ·  {} 口铃  ·  {} 分", self.rung, session.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};
    use std::collections::VecDeque;

    fn route(game: &Ruins, goal: Vec2) -> Vec<Vec2> {
        let start = (game.pos / 66.).round() * 66.;
        let mut queue = VecDeque::from([(start, vec![])]);
        let mut seen = vec![start];
        while let Some((p, path)) = queue.pop_front() {
            if p == goal {
                return path;
            }
            for dir in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let next = p + dir * 66.;
                if next.x.abs() > 264.
                    || next.y.abs() > 132.
                    || game.pillars.contains(&next)
                    || seen.contains(&next)
                {
                    continue;
                }
                seen.push(next);
                let mut steps = path.clone();
                steps.push(next);
                queue.push_back((next, steps));
            }
        }
        panic!("目标 {goal} 不可达")
    }

    #[test]
    fn every_map_can_be_cleared_by_swinging_and_dashing_at_guards() {
        for level in 1..=10 {
            let mut game = Ruins::new(level);
            let mut s = session(GameKind::Ruins, level);
            let mut frame = 0;
            for target in game.bells.clone().into_iter().chain([game.gate]) {
                for waypoint in route(&game, target) {
                    if let Some(i) = game.vents.iter().position(|&p| p == waypoint) {
                        // 等地火熄灭或留有足够的穿越时间再动身。
                        while Ruins::fire_phase(frame, i) > 70 && !s.finished {
                            frame += 1;
                            game.step(
                                Controls {
                                    held: true,
                                    secondary: game
                                        .ghosts
                                        .iter()
                                        .any(|g| g.ward && g.pos.distance(game.pos) < 54.),
                                    ..default()
                                },
                                &mut s,
                                frame,
                            );
                        }
                    }
                    for _ in 0..24 {
                        if s.finished || game.pos.distance(waypoint) < 2. {
                            break;
                        }
                        frame += 1;
                        game.step(
                            Controls {
                                held: true,
                                movement: waypoint - game.pos,
                                secondary: game
                                    .ghosts
                                    .iter()
                                    .any(|g| g.ward && g.pos.distance(game.pos) < 54.),
                                ..default()
                            },
                            &mut s,
                            frame,
                        );
                    }
                }
            }
            for _ in 0..720 {
                if s.finished {
                    break;
                }
                let guard = game
                    .ghosts
                    .iter()
                    .find(|g| g.ward && g.pos.distance(game.pos) < 65.);
                let direction = guard.map_or(game.gate, |g| g.pos) - game.pos;
                frame += 1;
                game.step(
                    Controls {
                        held: true,
                        secondary: guard.is_some() && game.dash == 0,
                        movement: direction,
                        ..default()
                    },
                    &mut s,
                    frame,
                );
            }
            assert!(
                s.won && s.score > 0 && game.chained,
                "第 {level} 关停在 {}，已敲 {} 口",
                game.pos,
                game.rung
            );
        }
    }

    #[test]
    fn an_enemy_entering_the_arc_is_hit_once_per_swing() {
        let mut game = Ruins::new(10);
        let mut s = session(GameKind::Ruins, 10);
        let boss = game.ghosts.iter_mut().find(|g| g.boss).unwrap();
        boss.pos = game.pos + Vec2::Y * 70.;
        game.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            1,
        );
        for frame in 2..=10 {
            game.step(default(), &mut s, frame);
        }
        assert_eq!(game.ghosts.iter().find(|g| g.boss).unwrap().hp, 4);
    }

    #[test]
    fn a_bell_recharges_the_dash_and_the_echo_can_break_a_ward() {
        let mut game = Ruins::new(3);
        let mut s = session(GameKind::Ruins, 3);
        game.pos = game.bells[0];
        game.dash = 29;
        game.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            1,
        );
        assert_eq!(game.dash, 0);
        let guard = game
            .ghosts
            .iter_mut()
            .find(|g| g.ward)
            .expect("敲铃唤醒守卫");
        guard.pos = game.pos + Vec2::X * 29.;
        game.step(default(), &mut s, 2);
        assert!(game.ghosts.iter().any(|g| g.ward));
        game.step(
            Controls {
                secondary: true,
                ..default()
            },
            &mut s,
            3,
        );
        assert!(!game.ghosts.iter().any(|g| g.ward));
    }

    #[test]
    fn wrong_bell_and_closed_gate_do_not_advance() {
        let mut game = Ruins::new(1);
        let mut s = session(GameKind::Ruins, 1);
        game.pos = game.bells[1];
        game.step(
            Controls {
                primary: true,
                ..default()
            },
            &mut s,
            1,
        );
        assert_eq!(game.rung, 0);
        game.pos = game.gate;
        game.step(default(), &mut s, 2);
        assert!(!s.finished);
    }

    #[test]
    fn dash_protects_from_fire_but_cannot_cross_stone() {
        let mut game = Ruins::new(4);
        let mut s = session(GameKind::Ruins, 4);
        game.pos = game.vents[0];
        game.step(
            Controls {
                movement: Vec2::Y,
                secondary: true,
                ..default()
            },
            &mut s,
            108,
        );
        assert_eq!(s.lives, 3);
        for frame in 109..118 {
            game.step(default(), &mut s, frame);
        }
        assert!(game.pos.y < 110.);
        assert_eq!(s.lives, 3);
        s.lives = 1;
        game.step(default(), &mut s, 118);
        assert!(s.finished && !s.won);
    }
}
