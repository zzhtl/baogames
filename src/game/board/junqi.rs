//! 双人明棋。固定镜像布阵让初学者和电脑看到同样的信息。
use super::rules::*;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Rank {
    Flag,
    Mine,
    Bomb,
    Engineer,
    Platoon,
    Company,
    Battalion,
    Regiment,
    Brigade,
    Division,
    General,
    Marshal,
}
use Rank::*;
impl Rank {
    pub fn label(self) -> &'static str {
        match self {
            Flag => "军旗",
            Mine => "地雷",
            Bomb => "炸弹",
            Engineer => "工兵",
            Platoon => "排长",
            Company => "连长",
            Battalion => "营长",
            Regiment => "团长",
            Brigade => "旅长",
            Division => "师长",
            General => "军长",
            Marshal => "司令",
        }
    }
}
pub(super) fn camp(p: Pos) -> bool {
    matches!((p.0, p.1.min(11 - p.1)), (1 | 3, 2 | 4) | (2, 3))
}
pub(super) fn base(p: Pos) -> bool {
    matches!((p.0, p.1), (1 | 3, 0 | 11))
}
pub(super) fn road(a: Pos, b: Pos) -> bool {
    if !b.inside(5, 12) || !a.inside(5, 12) {
        return false;
    }
    let (x, y) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
    if a.1.min(b.1) == 5 && a.1.max(b.1) == 6 {
        return x == 0 && a.0 % 2 == 0;
    }
    x + y == 1 || (x == 1 && y == 1 && (camp(a) || camp(b)))
}
pub(super) fn rail(a: Pos, b: Pos) -> bool {
    if !road(a, b) {
        return false;
    }
    (a.1 == b.1 && matches!(a.1, 1 | 5 | 6 | 10))
        || (a.0 == b.0 && matches!(a.0, 0 | 4) && a.1.min(b.1) >= 1 && a.1.max(b.1) <= 10)
}

#[derive(Clone, Default)]
pub(super) struct Junqi {
    pub cells: Grid<(Side, Rank), 5, 12>,
}
impl Junqi {
    pub fn new() -> Self {
        let mut board = Self::default();
        let rows = [
            [
                Some(Mine),
                Some(Flag),
                Some(Mine),
                Some(Platoon),
                Some(Company),
            ],
            [
                Some(Bomb),
                Some(Engineer),
                Some(Mine),
                Some(Engineer),
                Some(Bomb),
            ],
            [Some(Division), None, Some(Marshal), None, Some(Brigade)],
            [
                Some(Regiment),
                Some(Company),
                None,
                Some(Platoon),
                Some(Regiment),
            ],
            [Some(Division), None, Some(General), None, Some(Battalion)],
            [
                Some(Engineer),
                Some(Brigade),
                Some(Company),
                Some(Platoon),
                Some(Battalion),
            ],
        ];
        for (y, row) in rows.into_iter().enumerate() {
            for (x, r) in row.into_iter().enumerate() {
                if let Some(r) = r {
                    board
                        .cells
                        .set(Pos(x as i8, y as i8), Some((Side::Second, r)));
                    board
                        .cells
                        .set(Pos(4 - x as i8, 11 - y as i8), Some((Side::First, r)));
                }
            }
        }
        board
    }
    pub fn has_flag(&self, s: Side) -> bool {
        self.cells.occupied().any(|(_, v)| v == (s, Flag))
    }
    pub fn legal(&self, s: Side) -> Vec<Play> {
        let mut moves = Vec::new();
        for (from, (_, rank)) in self.cells.occupied().filter(|(_, v)| v.0 == s) {
            if matches!(rank, Flag | Mine) || base(from) {
                continue;
            }
            let mut reachable = Grid::<(), 5, 12>::default();
            for (dx, dy) in AROUND {
                let to = from.offset(dx, dy);
                if road(from, to) {
                    reachable.set(to, Some(()));
                }
            }
            let mut visited = Grid::<(), 5, 12>::default();
            visited.set(from, Some(()));
            let mut frontier = vec![from];
            while let Some(p) = frontier.pop() {
                for (dx, dy) in ORTHO {
                    let to = p.offset(dx, dy);
                    if !rail(p, to) || visited.get(to).is_some() {
                        continue;
                    }
                    if rank != Engineer && to.0 != from.0 && to.1 != from.1 {
                        continue;
                    }
                    reachable.set(to, Some(()));
                    visited.set(to, Some(()));
                    if self.cells.get(to).is_none() {
                        frontier.push(to);
                    }
                }
            }
            for (to, ()) in reachable.occupied() {
                if self
                    .cells
                    .get(to)
                    .is_none_or(|(owner, _)| owner != s && !camp(to))
                {
                    moves.push(Play::Slide(from, to));
                }
            }
        }
        moves
    }
    pub fn play(&mut self, mv: Play) {
        let Play::Slide(from, to) = mv else {
            return;
        };
        let Some(attacker @ (_, a)) = self.cells.get(from) else {
            return;
        };
        self.cells.set(from, None);
        let survivor = match self.cells.get(to) {
            None | Some((_, Flag)) => Some(attacker),
            Some((_, b)) if a == Bomb || b == Bomb => None,
            Some(defender @ (_, Mine)) => Some(if a == Engineer { attacker } else { defender }),
            Some(defender @ (_, b)) => match a.cmp(&b) {
                Ordering::Greater => Some(attacker),
                Ordering::Equal => None,
                Ordering::Less => Some(defender),
            },
        };
        self.cells.set(to, survivor);
    }
    pub fn score(&self) -> i32 {
        self.cells
            .occupied()
            .map(|(p, (s, r))| {
                let advance = i32::from(if s == Side::First { 11 - p.1 } else { p.1 });
                let material = match r {
                    Flag => 12000,
                    Mine => 110,
                    Bomb => 320,
                    Engineer => 170,
                    _ => 75 + (r as i32 - 3) * 45,
                };
                s.sign()
                    * (material
                        + if matches!(r, Flag | Mine) {
                            0
                        } else {
                            advance * 4 + i32::from(camp(p)) * 8
                        })
            })
            .sum()
    }
}
