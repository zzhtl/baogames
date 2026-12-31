use super::{Controls, GameSession, SfxKind, point, walk};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    (
        "开幕第一刷",
        "抢涂光圈！每六秒，圈内领先的颜色会向四周扩散。",
    ),
    ("借道", "运颜料的木箱到了。绕过箱子，抢下两侧的空地。"),
    ("双桥", "两条路都通向粉队的地盘。试着涂掉对方的颜色。"),
    ("浪花", "船长想看一朵大浪花。攒满能量，在粉色里泼墨！"),
    ("追风", "粉队换上了快轮子。迎着它来时的路线喷墨。"),
    ("狭路相逢", "粉队也学会了泼墨。抢回刚被盖住的颜色！"),
    ("环岛", "船队驶过环礁，从木箱之间的缝隙冲出去。"),
    ("晚潮", "涨潮了，最后的空地藏在舷边。别放过四个角落。"),
    ("决赛门票", "还差一面彩旗。把泼墨留给最后的反超。"),
    ("满帆归航", "最后一场，赢下船长的彩旗，让全岛一起扬帆！"),
];

pub(super) const DURATION: u32 = 30 * 60;
pub(super) const PERIOD: u32 = 6 * 60;
pub(super) const FULL: usize = 6200;
pub(super) const W: usize = 300;
pub(super) const H: usize = 170;
pub(super) const RADIUS: [usize; 2] = [96, 70];
const EMPTY: u8 = 2;
const CRATE: u8 = 3;
const CYAN: u8 = 0;
const PINK: u8 = 1;

// 每关沿中心对称布置木箱，格号从左上角开始。
const CRATES: [&[usize]; 10] = [
    &[],
    &[12],
    &[11, 15],
    &[3, 19],
    &[10, 14, 21],
    &[5, 12, 20],
    &[2, 15, 19],
    &[4, 11, 14, 21],
    &[1, 12, 16, 20],
    &[3, 10, 14, 16, 21],
];

fn cell(i: usize) -> Vec2 {
    point(i % 9, i / 9)
}

pub(super) struct Brush {
    pub pos: Vec2,
    pub dir: Vec2,
    pub charge: usize,
    pub spray: u8,
    pub wave: u8,
    pub center: Vec2,
}

impl Brush {
    fn new(pos: Vec2, dir: Vec2) -> Self {
        Self {
            pos,
            dir,
            charge: 0,
            spray: 0,
            wave: 0,
            center: pos,
        }
    }
}

pub(super) struct Paint {
    pub robots: [Brush; 2],
    pub crates: Vec<Vec2>,
    // 一像素对应场上 2×2 单位。渲染和判分共用同一份归属。
    pub pixels: Vec<u8>,
    pub area: [usize; 2],
    pub available: usize,
    pub beacon: Vec2,
    pub captured: bool,
    pub splashed: bool,
    pub flare: Option<(Vec2, u8, u8)>,
    target: usize,
    visited: [u32; 45],
}

impl Paint {
    pub fn new(level: u8) -> Self {
        let mut game = Self {
            robots: [
                Brush::new(cell(18), Vec2::X),
                Brush::new(cell(26), Vec2::NEG_X),
            ],
            crates: vec![],
            pixels: vec![EMPTY; W * H],
            area: [0; 2],
            available: W * H,
            beacon: cell(22),
            captured: false,
            splashed: false,
            flare: None,
            target: 26,
            visited: [0; 45],
        };
        for &i in CRATES[level as usize - 1] {
            for p in [cell(i), cell(44 - i)] {
                game.crates.push(p);
                let (cx, cy) = Self::pixel(p);
                for y in cy - 10..cy + 10 {
                    game.pixels[y * W + cx - 10..y * W + cx + 10].fill(CRATE);
                }
                game.available -= 400;
            }
        }
        for team in [CYAN, PINK] {
            game.stamp(game.robots[team as usize].pos, 34, team);
        }
        game
    }

    fn pixel(p: Vec2) -> (usize, usize) {
        (((300. + p.x) * 0.5) as usize, ((170. - p.y) * 0.5) as usize)
    }

    fn stamp(&mut self, pos: Vec2, radius: usize, team: u8) {
        let (x, y) = Self::pixel(pos);
        let r = radius / 2;
        for row in y.saturating_sub(r)..=(y + r).min(H - 1) {
            for col in x.saturating_sub(r)..=(x + r).min(W - 1) {
                let old = &mut self.pixels[row * W + col];
                if *old == team
                    || *old == CRATE
                    || col.abs_diff(x).pow(2) + row.abs_diff(y).pow(2) > r * r
                {
                    continue;
                }
                if *old != EMPTY {
                    self.area[*old as usize] -= 1;
                }
                *old = team;
                self.area[team as usize] += 1;
                self.robots[team as usize].charge =
                    (self.robots[team as usize].charge + 1).min(FULL);
            }
        }
    }

    // 通常优先走没刷过的格子，后半程的对手会在光圈扩散前抢回据点。
    fn rival_direction(&mut self, frame: u32, level: u8) -> Vec2 {
        let pos = self.robots[1].pos;
        if pos.distance(cell(self.target)) < 3. {
            let i = self.target;
            self.visited[i] = frame;
            let contest =
                level >= 6 && PERIOD - frame % PERIOD <= 108 && self.owner() != Some(PINK);
            self.target = [i + 9, i.wrapping_sub(1), i.wrapping_sub(9), i + 1]
                .into_iter()
                .filter(|&n| {
                    n < 45 && cell(n).distance(cell(i)) == 66. && !self.crates.contains(&cell(n))
                })
                .min_by_key(|&n| {
                    let (x, y) = Self::pixel(cell(n));
                    let detour = if contest {
                        6 * cell(n).distance(self.beacon) as u32
                    } else {
                        0
                    };
                    self.visited[n]
                        + detour
                        + if self.pixels[y * W + x] == PINK {
                            120
                        } else {
                            0
                        }
                })
                .expect("每个停靠点都有出口");
        }
        (cell(self.target) - pos).normalize_or_zero()
    }

    fn brush(&mut self, team: u8, delta: Vec2, spray: bool, burst: bool, cooldown: u8) -> bool {
        let robot = &mut self.robots[team as usize];
        robot.spray = robot.spray.saturating_sub(1);
        robot.wave = robot.wave.saturating_sub(1);
        if delta != Vec2::ZERO {
            robot.dir = delta.normalize();
            walk(&mut robot.pos, delta, &self.crates);
        }
        let (pos, dir) = (robot.pos, robot.dir);
        let splash = burst && robot.charge == FULL;
        let fire = spray && robot.spray == 0;
        if fire {
            robot.spray = cooldown;
        }
        if splash {
            robot.wave = 24;
            robot.center = pos;
        }
        self.stamp(pos, 19, team);
        if fire {
            for step in 1..=5 {
                let p = pos + dir * (step as f32 * 19.);
                if p.x.abs() >= 300.
                    || p.y.abs() >= 170.
                    || self
                        .crates
                        .iter()
                        .any(|&c| (c - p).abs().max_element() <= 20.)
                {
                    break;
                }
                self.stamp(p, 16 + step * 2, team);
                let dot = p + dir.perp() * if step % 2 == 0 { 27. } else { -23. };
                if dot.x.abs() < 300. && dot.y.abs() < 170. {
                    self.stamp(dot, 6, team);
                }
            }
        }
        if splash {
            self.stamp(pos, RADIUS[team as usize], team);
            self.robots[team as usize].charge = 0;
        }
        splash
    }

    // 取圈内九个落点的多数颜色，恰好平分时谁都不会得到奖励。
    pub fn owner(&self) -> Option<u8> {
        let mut lead = 0;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let (x, y) = Self::pixel(self.beacon + Vec2::new(dx as f32, dy as f32) * 23.);
                lead += match self.pixels[y * W + x] {
                    CYAN => 1,
                    PINK => -1,
                    _ => 0,
                };
            }
        }
        if lead > 0 {
            Some(CYAN)
        } else if lead < 0 {
            Some(PINK)
        } else {
            None
        }
    }

    fn pulse(&mut self, frame: u32) {
        if let Some(team) = self.owner() {
            self.captured |= team == CYAN;
            let charge = self.robots[team as usize].charge;
            self.stamp(self.beacon, 107, team);
            self.robots[team as usize].charge = charge;
            self.flare = Some((self.beacon, team, 30));
        }
        // 从中点移向四角，跳过本关木箱。
        let Some(&i) = [22, 12, 32, 30, 14].get((frame / PERIOD) as usize) else {
            return;
        };
        self.beacon = [i, i + 1, i - 1, 22]
            .map(cell)
            .into_iter()
            .find(|p| !self.crates.contains(p))
            .expect("中点始终空闲");
    }

    pub fn percent(&self, team: usize) -> f32 {
        100. * self.area[team] as f32 / self.available as f32
    }

    pub fn step(
        &mut self,
        input: Controls,
        session: &mut GameSession,
        frame: u32,
    ) -> Option<SfxKind> {
        let dir = input.direction(self.robots[0].pos);
        let splash = self.brush(
            CYAN,
            dir * 3.5,
            input.primary || input.held,
            input.secondary,
            14,
        );
        let level = session.level;
        self.splashed |= splash;
        let rival = self.rival_direction(frame, level);
        self.brush(
            PINK,
            rival * (1.5 + level as f32 * 0.14),
            true,
            level >= 6,
            54 - level * 3,
        );
        self.flare = self
            .flare
            .and_then(|(p, team, t)| t.checked_sub(1).map(|t| (p, team, t)));
        if frame.is_multiple_of(PERIOD) {
            self.pulse(frame);
        }
        session.score = self.area[0] as u32;
        if frame >= DURATION {
            session.finished = true;
            session.won = self.area[0] > self.area[1];
            let result = if self.area[0] == self.area[1] {
                "平局，再试一次"
            } else if session.won && level == 10 {
                "扬帆归航！"
            } else if session.won {
                "赢得彩旗！"
            } else {
                if self.captured {
                    "喷掉粉色地盘"
                } else {
                    "倒数前抢圈"
                }
            };
            session.status = format!("{result}    青 {}  ·  粉 {}", self.area[0], self.area[1]);
        }
        if self.flare.is_some_and(|(_, _, t)| t == 30) {
            Some(SfxKind::ExplosionBig)
        } else {
            splash.then_some(SfxKind::Powerup)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    fn check_area(game: &Paint) {
        for team in [CYAN, PINK] {
            assert_eq!(
                game.area[team as usize],
                game.pixels.iter().filter(|&&p| p == team).count()
            );
        }
        assert_eq!(
            game.available,
            game.pixels.iter().filter(|&&p| p != CRATE).count()
        );
    }

    #[test]
    fn capturing_the_beacon_spreads_ink_without_fueling_another_burst() {
        let mut g = Paint::new(1);
        let p = g.beacon;
        assert_eq!(g.owner(), None);
        g.stamp(p, 53, CYAN);
        assert_eq!(g.owner(), Some(CYAN));
        let (area, charge) = (g.area[0], g.robots[0].charge);
        g.pulse(PERIOD);
        assert!(g.area[0] > area);
        assert_eq!(g.robots[0].charge, charge);
        assert_ne!(g.beacon, p);
        check_area(&g);
    }

    #[test]
    fn repaint_transfers_only_the_changed_area_and_preserves_crates() {
        let mut game = Paint::new(2);
        let initial = game.area;
        let pos = game.robots[1].pos;
        game.stamp(pos, 34, CYAN);
        assert_eq!(game.area, [initial[0] * 2, 0]);
        let charge = game.robots[0].charge;
        game.stamp(pos, 34, CYAN);
        assert_eq!(game.robots[0].charge, charge);
        game.stamp(game.crates[0], 96, PINK);
        check_area(&game);
        assert_eq!(game.available, W * H - 800);
    }

    #[test]
    fn burst_needs_a_full_meter_and_cannot_recharge_itself() {
        let mut game = Paint::new(1);
        assert!(!game.brush(CYAN, Vec2::ZERO, false, true, 14));
        game.robots[0].charge = FULL;
        let old = game.area[0];
        assert!(game.brush(CYAN, Vec2::ZERO, false, true, 14));
        assert!(game.area[0] > old + 3000);
        assert_eq!(game.robots[0].charge, 0);
    }

    #[test]
    fn rival_paints_the_deck_and_wins_against_idle_player_on_every_map() {
        for level in 1..=10 {
            let mut game = Paint::new(level);
            let mut s = session(GameKind::Paint, level);
            for frame in 1..=DURATION {
                assert!(!s.finished);
                game.step(default(), &mut s, frame);
            }
            check_area(&game);
            assert!(s.finished && !s.won);
            assert!(
                game.percent(1) > 35.,
                "第 {level} 关巡航面积 {}",
                game.percent(1)
            );
        }
    }

    #[test]
    fn painting_lanes_and_contesting_beacons_can_win_on_every_deck() {
        for level in 1..=10 {
            let mut game = Paint::new(level);
            let mut s = session(GameKind::Paint, level);
            let mut visited = [0; 45];
            let mut target = 18;
            for frame in 1..=DURATION {
                let pos = game.robots[0].pos;
                let contest = PERIOD - frame % PERIOD <= 120;
                if pos.distance(cell(target)) < 4. && !(contest && cell(target) == game.beacon) {
                    let i = target;
                    visited[i] = frame;
                    target = (0..45)
                        .filter(|&n| {
                            cell(n).distance(cell(i)) == 66. && !game.crates.contains(&cell(n))
                        })
                        .min_by_key(|&n| {
                            let (x, y) = Paint::pixel(cell(n));
                            if contest {
                                return cell(n).distance(game.beacon) as u32;
                            }
                            visited[n]
                                + if game.pixels[y * W + x] == CYAN {
                                    300
                                } else {
                                    0
                                }
                        })
                        .unwrap();
                }
                let input = Controls {
                    movement: cell(target) - pos,
                    held: true,
                    secondary: game.robots[0].charge == FULL
                        && (!contest || frame % PERIOD == PERIOD - 1),
                    ..default()
                };
                game.step(input, &mut s, frame);
            }
            check_area(&game);
            assert!(s.won, "第 {level} 关 {:?}", game.area);
            assert!(game.splashed && game.captured, "第 {level} 关");
        }
    }
}
