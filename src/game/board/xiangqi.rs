use super::rules::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Man {
    King,
    Guard,
    Elephant,
    Horse,
    Rook,
    Cannon,
    Pawn,
}
use Man::*;
impl Man {
    pub fn label(self, s: Side) -> &'static str {
        match (self, s) {
            (King, Side::First) => "帅",
            (King, _) => "将",
            (Guard, Side::First) => "仕",
            (Guard, _) => "士",
            (Elephant, Side::First) => "相",
            (Elephant, _) => "象",
            (Horse, _) => "马",
            (Rook, _) => "车",
            (Cannon, _) => "炮",
            (Pawn, Side::First) => "兵",
            (Pawn, _) => "卒",
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Xiangqi {
    pub cells: Grid<(Side, Man), 9, 10>,
}
impl Xiangqi {
    pub fn new() -> Self {
        let mut g = Self::default();
        for (side, back, gun, soldier) in [(Side::First, 9, 7, 6), (Side::Second, 0, 2, 3)] {
            for (x, m) in [
                Rook, Horse, Elephant, Guard, King, Guard, Elephant, Horse, Rook,
            ]
            .into_iter()
            .enumerate()
            {
                g.cells.set(Pos(x as i8, back), Some((side, m)));
            }
            for x in [1, 7] {
                g.cells.set(Pos(x, gun), Some((side, Cannon)));
            }
            for x in [0, 2, 4, 6, 8] {
                g.cells.set(Pos(x, soldier), Some((side, Pawn)));
            }
        }
        g
    }
    fn reaches(&self, a: Pos, b: Pos, s: Side, m: Man) -> bool {
        if a == b {
            return false;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (x, y) = (dx.abs(), dy.abs());
        let palace = (3..=5).contains(&b.0) && if s == Side::First { b.1 >= 7 } else { b.1 <= 2 };
        let forward = if s == Side::First { -1 } else { 1 };
        let crossed = if s == Side::First { a.1 <= 4 } else { a.1 >= 5 };
        let between = || {
            (1..x.max(y))
                .filter(|&i| {
                    self.cells
                        .get(a.offset(i * dx.signum(), i * dy.signum()))
                        .is_some()
                })
                .count()
        };
        match m {
            King => {
                (palace && x + y == 1)
                    || (x == 0 && self.cells.get(b) == Some((s.other(), King)) && between() == 0)
            }
            Guard => palace && x == 1 && y == 1,
            Elephant => {
                x == 2
                    && y == 2
                    && (if s == Side::First { b.1 >= 5 } else { b.1 <= 4 })
                    && self.cells.get(a.offset(dx / 2, dy / 2)).is_none()
            }
            Horse => x * y == 2 && self.cells.get(a.offset(dx / 2, dy / 2)).is_none(),
            Rook => (x == 0 || y == 0) && between() == 0,
            Cannon => (x == 0 || y == 0) && between() == usize::from(self.cells.get(b).is_some()),
            Pawn => (dx == 0 && dy == forward) || (crossed && y == 0 && x == 1),
        }
    }
    pub fn in_check(&self, s: Side) -> bool {
        let Some((king, _)) = self.cells.occupied().find(|(_, v)| *v == (s, King)) else {
            return true;
        };
        self.cells
            .occupied()
            .any(|(a, (other, m))| other != s && self.reaches(a, king, other, m))
    }
    pub fn legal(&self, s: Side) -> Vec<Play> {
        let mut moves = Vec::new();
        for (a, (_, m)) in self.cells.occupied().filter(|(_, v)| v.0 == s) {
            for b in points(9, 10) {
                if self
                    .cells
                    .get(b)
                    .is_some_and(|(owner, p)| owner == s || p == King)
                    || !self.reaches(a, b, s, m)
                {
                    continue;
                }
                let mut next = self.clone();
                next.cells.slide(a, b);
                if !next.in_check(s) {
                    moves.push(Play::Slide(a, b));
                }
            }
        }
        moves
    }
    pub fn play(&mut self, mv: Play) {
        if let Play::Slide(a, b) = mv {
            self.cells.slide(a, b);
        }
    }
    pub fn score(&self) -> i32 {
        self.cells
            .occupied()
            .map(|(p, (s, m))| {
                let advance = i32::from(if s == Side::First { 9 - p.1 } else { p.1 });
                let center = i32::from(4 - (4 - p.0).abs());
                s.sign()
                    * match m {
                        King => 10000,
                        Rook => 900 + center * 3,
                        Horse => 410 + center * 6 + advance * 2,
                        Cannon => 460 + center * 2,
                        Guard | Elephant => 200,
                        Pawn => 70 + advance * 8 + if advance >= 5 { 55 + center * 4 } else { 0 },
                    }
            })
            .sum()
    }
}
