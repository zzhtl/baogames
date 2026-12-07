use super::rules::*;
use std::cmp::Ordering;

#[derive(Clone, Default)]
pub(super) struct Reversi {
    pub cells: Grid<Side, 8, 8>,
}
impl Reversi {
    pub fn new() -> Self {
        let mut g = Self::default();
        for (p, s) in [
            (Pos(3, 3), Side::Second),
            (Pos(4, 4), Side::Second),
            (Pos(3, 4), Side::First),
            (Pos(4, 3), Side::First),
        ] {
            g.cells.set(p, Some(s));
        }
        g
    }
    fn run(&self, s: Side, p: Pos, dx: i8, dy: i8) -> i8 {
        let mut q = p.offset(dx, dy);
        let mut n = 0;
        while self.cells.get(q) == Some(s.other()) {
            n += 1;
            q = q.offset(dx, dy);
        }
        if self.cells.get(q) == Some(s) { n } else { 0 }
    }
    fn placements(&self, s: Side) -> impl Iterator<Item = Pos> + '_ {
        points(8, 8).filter(move |&p| {
            self.cells.get(p).is_none() && AROUND.iter().any(|&(dx, dy)| self.run(s, p, dx, dy) > 0)
        })
    }
    pub fn legal(&self, s: Side) -> Vec<Play> {
        let mut moves: Vec<_> = self.placements(s).map(Play::Place).collect();
        if moves.is_empty() && self.placements(s.other()).next().is_some() {
            moves.push(Play::Pass);
        }
        moves
    }
    pub fn play(&mut self, s: Side, mv: Play) {
        if let Play::Place(p) = mv {
            self.cells.set(p, Some(s));
            for (dx, dy) in AROUND {
                for i in 1..=self.run(s, p, dx, dy) {
                    self.cells.set(p.offset(i * dx, i * dy), Some(s));
                }
            }
        }
    }
    pub fn counts(&self) -> [usize; 2] {
        let mut c = [0; 2];
        for (_, s) in self.cells.occupied() {
            c[s as usize] += 1;
        }
        c
    }
    pub fn result(&self) -> Outcome {
        let [a, b] = self.counts();
        match a.cmp(&b) {
            Ordering::Greater => Outcome::Win(Side::First),
            Ordering::Less => Outcome::Win(Side::Second),
            Ordering::Equal => Outcome::Draw,
        }
    }
    pub fn score(&self) -> i32 {
        self.cells
            .occupied()
            .map(|(p, s)| {
                let x = p.0.min(7 - p.0);
                let y = p.1.min(7 - p.1);
                let corner = Pos(if p.0 < 4 { 0 } else { 7 }, if p.1 < 4 { 0 } else { 7 });
                let weight = match (x, y) {
                    (0, 0) => 110,
                    (0, 1) | (1, 0) | (1, 1) if self.cells.get(corner).is_none() => -22,
                    (0, _) | (_, 0) => 12,
                    _ => 3,
                };
                s.sign() * weight
            })
            .sum()
    }
}
