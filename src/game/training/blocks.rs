//! 堆积木。每格只存落地的方块数，从上到下依次是后排到前排。
use super::logic::{Action, Outcome};
use rand::Rng;

const JUNIOR: [&[u8]; 10] = [
    &[2, 1, 1, 0],
    &[1, 2, 0, 2],
    &[2, 1, 1, 2],
    &[3, 2, 2, 1],
    &[0, 1, 0, 1, 2, 1, 0, 1, 0],
    &[2, 1, 2, 1, 0, 1, 0, 0, 0],
    &[0, 2, 1, 0, 2, 1, 0, 2, 1],
    &[3, 0, 3, 2, 0, 2, 1, 1, 1],
    &[0, 2, 0, 2, 3, 2, 1, 2, 1],
    &[3, 2, 1, 2, 1, 0, 1, 2, 3],
];
const SENIOR: [&[u8]; 10] = [
    &[2, 2, 0, 1, 2, 2, 0, 0, 1],
    &[1, 2, 3, 1, 0, 2, 2, 1, 1],
    &[0, 2, 0, 1, 1, 1, 0, 1, 0],
    &[3, 1, 0, 0, 2, 1, 0, 0, 2],
    &[0, 3, 1, 2, 2, 0, 1, 0, 2],
    &[1, 2, 1, 2, 3, 2, 0, 1, 1],
    &[0, 2, 0, 0, 1, 2, 1, 0, 0, 1, 3, 1, 0, 0, 1, 0],
    &[3, 2, 2, 3, 1, 0, 0, 1, 1, 0, 0, 1, 2, 0, 0, 2],
    &[1, 0, 0, 0, 2, 3, 1, 0, 0, 1, 4, 2, 0, 1, 2, 1],
    &[0, 3, 1, 0, 1, 2, 2, 4, 2, 0, 3, 1, 1, 1, 2, 0],
];

#[derive(Clone, Debug)]
pub(super) struct Blocks {
    pub n: usize,
    pub model: Vec<u8>,
    pub built: Vec<u8>,
    pub views: bool,
    pub added: Option<usize>,
}

impl Blocks {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        let model = if junior { JUNIOR } else { SENIOR }[level - 1];
        let mut game = Self {
            n: model.len().isqrt(),
            model: model.to_vec(),
            built: vec![0; model.len()],
            views: !junior && level >= 3,
            added: None,
        };
        if level > 1 {
            for _ in 0..rng.gen_range(0..4) {
                game.turn();
            }
        }
        game
    }

    pub fn limit(&self) -> u8 {
        self.model.iter().copied().max().expect("每关都有样图")
    }

    // 右视图的左端对应前排，正面和右面共用同一条竖棱。
    pub fn profile(&self, board: &[u8], right: bool, column: usize) -> u8 {
        (0..self.n)
            .map(|k| {
                let i = if right {
                    (self.n - 1 - column) * self.n + k
                } else {
                    k * self.n + column
                };
                board[i]
            })
            .max()
            .unwrap_or(0)
    }

    pub fn matches_view(&self, right: bool) -> bool {
        (0..self.n)
            .all(|i| self.profile(&self.model, right, i) == self.profile(&self.built, right, i))
    }

    pub fn footprint_matches(&self) -> bool {
        self.model
            .iter()
            .zip(&self.built)
            .all(|(&a, &b)| (a == 0) == (b == 0))
    }

    pub fn solved(&self) -> bool {
        if !self.views {
            return self.model == self.built;
        }
        // 多个不同的立体结构可能有相同的三视图，题面给出的条件全部满足就算成功。
        self.built.iter().sum::<u8>() == self.model.iter().sum::<u8>()
            && self.footprint_matches()
            && self.matches_view(false)
            && self.matches_view(true)
    }

    fn turn(&mut self) {
        let n = self.n;
        for board in [&mut self.model, &mut self.built] {
            let old = board.clone();
            for (i, &h) in old.iter().enumerate() {
                board[(i % n) * n + n - 1 - i / n] = h;
            }
        }
    }

    pub fn act(&mut self, action: Action, cursor: &mut usize) -> Outcome {
        self.added = None;
        let turn = self.built.len();
        match action {
            Action::Move(dx, dy) => {
                if *cursor == turn {
                    if dy < 0 {
                        *cursor = turn - self.n;
                    }
                } else {
                    let col = (*cursor % self.n)
                        .saturating_add_signed(dx as isize)
                        .min(self.n - 1);
                    let row = (*cursor / self.n).saturating_add_signed(dy as isize);
                    *cursor = (row * self.n + col).min(turn);
                }
                return Outcome::Changed;
            }
            Action::Pick(i) if i > turn => return Outcome::Quiet,
            Action::Pick(i) => *cursor = i,
            _ => {}
        }
        if *cursor == turn {
            if action == Action::Secondary {
                return Outcome::Quiet;
            }
            self.turn();
            return Outcome::Changed;
        }
        let limit = self.limit();
        let height = &mut self.built[*cursor];
        if action == Action::Secondary {
            if *height == 0 {
                return Outcome::Quiet;
            }
            *height -= 1;
        } else if *height < limit {
            *height += 1;
            self.added = Some(*cursor);
        } else {
            return Outcome::Quiet;
        }
        if self.solved() {
            Outcome::Solved
        } else {
            Outcome::Changed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn all_models_can_be_built_and_turning_keeps_work_in_progress() {
        let mut rng = StdRng::seed_from_u64(51);
        for junior in [true, false] {
            for level in 1..=10 {
                let mut g = Blocks::new(junior, level, &mut rng);
                let mut cursor = 0;
                let mut result = Outcome::Quiet;
                for (i, h) in g.model.clone().into_iter().enumerate() {
                    for _ in 0..h {
                        assert!(!g.solved());
                        result = g.act(Action::Pick(i), &mut cursor);
                    }
                }
                assert_eq!(result, Outcome::Solved);
                let original = g.built.clone();
                for _ in 0..4 {
                    g.act(Action::Pick(g.built.len()), &mut cursor);
                    assert!(g.solved());
                }
                assert_eq!(original, g.built);
            }
        }
    }

    #[test]
    fn silhouettes_accept_other_structures_but_require_the_piece_count_and_footprint() {
        let mut g = Blocks {
            n: 2,
            model: vec![2, 1, 1, 2],
            built: vec![1, 2, 2, 1],
            views: true,
            added: None,
        };
        assert!(g.solved());
        g.views = false;
        assert!(!g.solved());
        g.views = true;
        g.built = vec![2, 2, 2, 2];
        assert!(!g.solved());
        g.built = vec![2, 2, 2, 0];
        assert!(!g.solved());
        g.built = vec![2, 2, 1, 1];
        assert!(!g.solved());
        g.built = vec![2, 1, 2, 1];
        assert!(!g.solved());
    }

    #[test]
    fn add_remove_rotate_and_navigate_without_floating_or_overflowing() {
        let mut g = Blocks::new(true, 1, &mut StdRng::seed_from_u64(51));
        let mut cursor = 0;
        for _ in 0..3 {
            g.act(Action::Primary, &mut cursor);
        }
        assert_eq!(g.built[0], 2);
        for _ in 0..2 {
            g.act(Action::Move(0, 1), &mut cursor);
        }
        assert_eq!(cursor, 4);
        g.act(Action::Primary, &mut cursor);
        assert_eq!(g.built, [0, 2, 0, 0]);
        g.act(Action::Move(0, -1), &mut cursor);
        assert_eq!(cursor, 2);
        g.act(Action::Pick(1), &mut cursor);
        for _ in 0..3 {
            g.act(Action::Secondary, &mut cursor);
        }
        assert_eq!(g.built, [0; 4]);
        assert_eq!(g.act(Action::Pick(98), &mut cursor), Outcome::Quiet);
    }
}
