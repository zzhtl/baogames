use super::rules::*;

const ROW: [i8; 17] = [1, 2, 3, 4, 13, 12, 11, 10, 9, 10, 11, 12, 13, 4, 3, 2, 1];
pub(super) const HEX: [(i8, i8); 6] = [(2, 0), (-2, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)];

#[derive(Clone, Default)]
pub(super) struct Halma {
    pub cells: Grid<Side, 25, 17>,
}
impl Halma {
    pub fn valid(p: Pos) -> bool {
        let Some(&n) = ROW.get(p.1 as usize) else {
            return false;
        };
        (p.0 - 12).abs() < n && (p.0 - (13 - n)) % 2 == 0
    }
    pub fn new() -> Self {
        let mut g = Self::default();
        for p in points(25, 17).filter(|&p| Self::valid(p)) {
            if p.1 < 4 {
                g.cells.set(p, Some(Side::Second));
            }
            if p.1 > 12 {
                g.cells.set(p, Some(Side::First));
            }
        }
        g
    }
    pub fn legal(&self, s: Side) -> Vec<Play> {
        let mut moves = Vec::new();
        for (from, _) in self.cells.occupied().filter(|(_, v)| *v == s) {
            let mut seen = Grid::<(), 25, 17>::default();
            seen.set(from, Some(()));
            let mut pending = vec![from];
            while let Some(p) = pending.pop() {
                for (dx, dy) in HEX {
                    let near = p.offset(dx, dy);
                    if !Self::valid(near) || near == from {
                        continue;
                    }
                    if self.cells.get(near).is_none() {
                        if p == from {
                            moves.push(Play::Slide(from, near));
                        }
                        continue;
                    }
                    let to = near.offset(dx, dy);
                    if Self::valid(to) && self.cells.get(to).is_none() && seen.get(to).is_none() {
                        seen.set(to, Some(()));
                        moves.push(Play::Slide(from, to));
                        pending.push(to);
                    }
                }
            }
        }
        moves
    }
    pub fn home(&self, s: Side) -> bool {
        self.cells
            .occupied()
            .filter(|(p, owner)| *owner == s && if s == Side::First { p.1 < 4 } else { p.1 > 12 })
            .count()
            == 10
    }
    pub fn score(&self) -> i32 {
        self.cells
            .occupied()
            .map(|(p, s)| {
                let dist = i32::from(if s == Side::First { p.1 } else { 16 - p.1 });
                s.sign()
                    * (250 - dist * dist - i32::from((p.0 - 12).abs()) * 2
                        + if dist <= 3 { 60 } else { 0 })
            })
            .sum()
    }
}
