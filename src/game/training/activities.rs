//! 益智第三页的题面和规则。坐标与光标一样，从左上角开始逐行编号。
use super::logic::{Action, Direction, Outcome};
use rand::{Rng, seq::SliceRandom};

impl Direction {
    fn neighbor(self, at: usize, n: usize) -> Option<usize> {
        let (dx, dy) = self.delta();
        let x = (at % n).checked_add_signed(dx as isize)?;
        let y = (at / n).checked_add_signed(dy as isize)?;
        (x < n && y < n).then_some(y * n + x)
    }

    fn turn(self, quarters: usize) -> Self {
        Self::ALL[(self as usize + quarters) % 4]
    }
}

#[derive(Clone, Debug)]
pub(super) struct StarTrail {
    pub n: usize,
    pub open: Vec<bool>,
    pub total: usize,
    pub path: Vec<usize>,
    pub hint: Option<usize>,
}

impl StarTrail {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        let (n, total) = if junior {
            (if level <= 4 { 3 } else { 4 }, 4 + level)
        } else {
            (if level <= 4 { 4 } else { 5 }, 9 + level + level / 3)
        };
        let mut game = Self {
            n,
            open: vec![true; n * n],
            total,
            path: vec![rng.gen_range(0..n * n)],
            hint: None,
        };
        let mut route = game.path.clone();
        // 先走出一条不重复的路，再把其余格子变成水面。
        assert!(game.extend(&mut route, rng));
        game.open.fill(false);
        for at in route {
            game.open[at] = true;
        }
        game
    }

    fn extend(&self, route: &mut Vec<usize>, rng: &mut impl Rng) -> bool {
        if route.len() == self.total {
            return true;
        }
        let at = route[route.len() - 1];
        let mut order = Direction::ALL;
        order.shuffle(rng);
        for direction in order {
            if let Some(next) = direction.neighbor(at, self.n)
                && self.open[next]
                && !route.contains(&next)
            {
                route.push(next);
                if self.extend(route, rng) {
                    return true;
                }
                route.pop();
            }
        }
        false
    }

    pub fn head(&self) -> usize {
        self.path[self.path.len() - 1]
    }

    pub fn adjacent(&self, at: usize) -> bool {
        Direction::ALL
            .iter()
            .any(|d| d.neighbor(self.head(), self.n) == Some(at))
    }

    pub fn act(&mut self, action: Action) -> Outcome {
        let at = match action {
            Action::Secondary => {
                if self.path.len() == 1 {
                    return Outcome::Quiet;
                }
                self.path.pop();
                self.hint = None;
                return Outcome::Changed;
            }
            Action::Primary => {
                if self.hint.is_some() {
                    return Outcome::Quiet;
                }
                // 孩子可能走出与出题时不同的路线，只提示当前仍能走通的下一格。
                let mut route = self.path.clone();
                self.hint = if self.extend(&mut route, &mut rand::thread_rng()) {
                    route.get(self.path.len()).copied()
                } else {
                    // 高亮来路，提示先撤销一步。
                    Some(self.path[self.path.len() - 2])
                };
                return Outcome::Changed;
            }
            Action::Move(dx, dy) => {
                let Some(at) = Direction::ALL
                    .iter()
                    .find(|d| d.delta() == (dx, dy))
                    .and_then(|d| d.neighbor(self.head(), self.n))
                else {
                    return Outcome::Quiet;
                };
                at
            }
            Action::Pick(at) => at,
        };
        if !self.adjacent(at) || !self.open[at] {
            return Outcome::Mistake("只能走到上下左右相邻的星星上");
        }
        if self.path.contains(&at) {
            return Outcome::Mistake("这里走过啦，想回去可以撤销");
        }
        self.path.push(at);
        self.hint = None;
        if self.path.len() == self.total {
            Outcome::Solved
        } else {
            Outcome::Changed
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Pipes {
    pub n: usize,
    pub start: usize,
    pub end: usize,
    pub cells: Vec<Option<[Direction; 2]>>,
}

impl Pipes {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        let n = if junior { 3 } else { 4 } + usize::from(level >= 6);
        let bends = (if junior { 1 } else { 2 } + (level - 1) / 3).min(n);
        let mut game = Self::connected(n, bends, rng);
        let mut occupied: Vec<_> = game
            .cells
            .iter()
            .enumerate()
            .filter_map(|(i, pipe)| pipe.map(|_| i))
            .collect();
        occupied.shuffle(rng);
        let turns = if junior { level } else { 2 + level };
        for &at in occupied.iter().take(turns) {
            game.rotate(
                at,
                if junior && level <= 2 || rng.gen_bool(0.5) {
                    3
                } else {
                    1
                },
            );
        }
        game
    }

    // 每列向右走一步，部分列先上下转弯。每段管子记录两个开口。
    fn connected(n: usize, bends: usize, rng: &mut impl Rng) -> Self {
        use Direction::*;
        let mut columns: Vec<_> = (0..n).collect();
        columns.shuffle(rng);
        let mut row = rng.gen_range(0..n);
        let start = row * n;
        let mut cells = vec![None; n * n];
        for x in 0..n {
            let mut inlet = Left;
            if columns[..bends].contains(&x) {
                let target = (row + rng.gen_range(1..n)) % n;
                let vertical = if target < row { Up } else { Down };
                while row != target {
                    cells[row * n + x] = Some([inlet, vertical]);
                    inlet = vertical.turn(2);
                    if target < row { row -= 1 } else { row += 1 }
                }
            }
            cells[row * n + x] = Some([inlet, Right]);
        }
        Self {
            n,
            start,
            end: row * n + n - 1,
            cells,
        }
    }

    fn rotate(&mut self, at: usize, turns: usize) {
        if let Some(pipe) = &mut self.cells[at] {
            *pipe = pipe.map(|d| d.turn(turns));
        }
    }

    pub fn flow(&self) -> (Vec<bool>, bool) {
        let mut wet = vec![false; self.cells.len()];
        let (mut at, mut inlet) = (self.start, Direction::Left);
        while let Some([a, b]) = self.cells[at] {
            let out = if inlet == a {
                b
            } else if inlet == b {
                a
            } else {
                break;
            };
            wet[at] = true;
            if at == self.end && out == Direction::Right {
                let all = self
                    .cells
                    .iter()
                    .enumerate()
                    .all(|(i, p)| p.is_none() || wet[i]);
                return (wet, all);
            }
            let Some(next) = out.neighbor(at, self.n) else {
                break;
            };
            at = next;
            inlet = out.turn(2);
        }
        (wet, false)
    }

    pub fn twist(&mut self, at: usize, clockwise: bool) -> Outcome {
        if self.cells[at].is_none() {
            return Outcome::Quiet;
        }
        self.rotate(at, if clockwise { 1 } else { 3 });
        if self.flow().1 {
            Outcome::Solved
        } else {
            Outcome::Changed
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Shells {
    pub count: usize,
    pub start: usize,
    pub swaps: Vec<(usize, usize)>,
    pub found: bool,
    elapsed: f32,
    seconds: f32,
}

impl Shells {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        let count = if junior { 3 } else { 4 } + usize::from(level >= 7);
        let start = rng.gen_range(0..count);
        let mut swaps = Vec::new();
        let moves = if junior { 2 + level / 3 } else { 3 + level / 2 };
        for step in 0..moves {
            // 首次一定移动目标，之后穿插无关交换，不连续原路换回。
            let mut pairs = Vec::new();
            for a in 0..count {
                for b in a + 1..count {
                    if (step > 0 || a == start || b == start) && swaps.last() != Some(&(a, b)) {
                        pairs.push((a, b));
                    }
                }
            }
            let pair = *pairs.choose(rng).expect("至少有三个贝壳");
            swaps.push(pair);
        }
        Self {
            count,
            start,
            swaps,
            found: false,
            elapsed: 0.0,
            seconds: if junior { 1.35 } else { 1.0 } - level as f32 * 0.038,
        }
    }

    // 负数时展示星星，整数部分是已完成的交换次数，小数部分用于插值。
    pub fn progress(&self) -> f32 {
        ((self.elapsed - 1.8) / self.seconds).max(-1.)
    }

    pub fn watching(&self) -> bool {
        self.progress() < self.swaps.len() as f32
    }

    pub fn answer(&self) -> usize {
        self.swaps.iter().copied().fold(self.start, swapped)
    }

    pub fn tick(&mut self, dt: f32) -> Outcome {
        if !self.watching() {
            return Outcome::Quiet;
        }
        let before = self.progress().floor();
        self.elapsed += dt;
        if self.progress().floor() != before {
            Outcome::Changed
        } else {
            Outcome::Quiet
        }
    }

    pub fn pick(&mut self, at: usize, replay: bool) -> Outcome {
        if replay {
            self.elapsed = 0.0;
            return Outcome::Changed;
        }
        if at == self.answer() {
            self.found = true;
            Outcome::Solved
        } else {
            self.elapsed = 0.0;
            Outcome::Mistake("星星躲开了，再跟着它看一遍")
        }
    }
}

fn swapped(i: usize, (a, b): (usize, usize)) -> usize {
    if i == a {
        b
    } else if i == b {
        a
    } else {
        i
    }
}

#[derive(Clone, Debug)]
pub(super) struct FishFocus {
    pub choices: &'static [Direction],
    pub focus: usize,
    pub fish: Vec<Direction>,
    repeated: bool,
}

impl FishFocus {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        use Direction::*;
        let choices: &[_] = if junior || level <= 3 {
            &[Left, Right]
        } else {
            &[Left, Up, Down, Right]
        };
        let count = match (junior, level) {
            (true, 1..=3) => 3,
            (true, 4..=7) | (false, 1..=3) => 5,
            _ => 9,
        };
        let focus = if junior && level <= 4 {
            count / 2
        } else {
            rng.gen_range(0..count)
        };
        let mut fish: Vec<_> = (0..count)
            .map(|_| *choices.choose(rng).expect("方向至少有左右两种"))
            .collect();
        let target = fish[focus];
        if fish.iter().all(|&d| d == target) {
            fish[(focus + 1) % count] = target.turn(2);
        }
        Self {
            choices,
            focus,
            fish,
            repeated: false,
        }
    }

    pub fn vary_from(&mut self, previous: &Self) {
        if self.fish[self.focus] != previous.fish[previous.focus] {
            return;
        }
        // 不连续出相同画面，也不让同一方向连续答对三次。
        if previous.repeated || self.focus == previous.focus && self.fish == previous.fish {
            for direction in &mut self.fish {
                *direction = direction.turn(2);
            }
        } else {
            self.repeated = true;
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct FruitSort {
    pub baskets: Vec<Vec<usize>>,
    pub capacity: usize,
    pub held: Option<usize>,
    pub history: Vec<(usize, usize)>,
}

impl FruitSort {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        let capacity = if junior { 2 } else { 3 } + usize::from(level >= 5);
        let colors = if junior { 2 } else { 3 } + level / 4;
        let mut fruits = [0, 10, 5, 6, 2];
        fruits.shuffle(rng);
        let mut baskets: Vec<_> = fruits[..colors]
            .iter()
            .map(|&f| vec![f; capacity])
            .collect();
        baskets.push(vec![]);
        let mut game = Self {
            baskets,
            capacity,
            held: None,
            history: vec![],
        };
        game.scramble(if junior { 2 + level / 2 } else { 3 + level }, rng);
        game.baskets.push(vec![]);
        game
    }

    // 从整篮倒推。拿走一颗后，原篮必须空着或露出同类，才能按正向规则拿回来。
    fn scramble(&mut self, moves: usize, rng: &mut impl Rng) {
        for step in 0..moves {
            let mut choices = vec![];
            for (i, src) in self.baskets.iter().enumerate() {
                let Some(&top) = src.last() else { continue };
                if src.len() > 1 && src[src.len() - 2] != top {
                    continue;
                }
                for (j, dst) in self.baskets.iter().enumerate() {
                    if dst.len() < self.capacity
                        && dst.last() != Some(&top)
                        && (step == 0 || !dst.is_empty())
                    {
                        choices.push((i, j));
                    }
                }
            }
            let Some(&(from, to)) = choices.choose(rng) else {
                break;
            };
            self.transfer(from, to);
        }
    }

    fn transfer(&mut self, from: usize, to: usize) {
        let fruit = self.baskets[from].pop().expect("只从有果子的篮子里拿");
        self.baskets[to].push(fruit);
    }

    pub fn sorted(&self) -> bool {
        self.baskets
            .iter()
            .all(|b| b.is_empty() || (b.len() == self.capacity && b.iter().all(|&f| f == b[0])))
    }

    pub fn pick(&mut self, to: usize, undo: bool) -> Outcome {
        if undo {
            if self.held.take().is_none() {
                let Some((from, to)) = self.history.pop() else {
                    return Outcome::Quiet;
                };
                self.transfer(to, from);
            }
            return Outcome::Changed;
        }
        let Some(from) = self.held else {
            if self.baskets[to].is_empty() {
                return Outcome::Quiet;
            }
            self.held = Some(to);
            return Outcome::Changed;
        };
        if from == to {
            self.held = None;
            return Outcome::Changed;
        }
        let dest = &self.baskets[to];
        if dest.len() == self.capacity {
            return Outcome::Mistake("这篮已经装满啦，换一个篮子");
        }
        if !dest.is_empty() && dest.last() != self.baskets[from].last() {
            return Outcome::Mistake("找一个空篮，或放在同样的图案上");
        }
        self.transfer(from, to);
        self.history.push((from, to));
        self.held = None;
        if self.sorted() {
            Outcome::Solved
        } else {
            Outcome::Changed
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Shadows {
    pub tokens: Vec<usize>,
    pub targets: Vec<usize>,
    pub marked: Vec<bool>,
}

impl Shadows {
    pub fn new(junior: bool, level: usize, rng: &mut impl Rng) -> Self {
        // 选外轮廓清楚的图案，避免靠内部纹理区分。
        let mut tokens = vec![
            0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 20, 21, 23,
        ];
        let count = if junior { 4 } else { 6 } + if level >= 5 { 2 } else { 0 };
        let pieces = if junior { 1 } else { 2 } + usize::from(level >= 3) + usize::from(level >= 8);
        tokens.shuffle(rng);
        tokens.truncate(count);
        let mut targets: Vec<_> = (0..count).collect();
        targets.shuffle(rng);
        targets.truncate(pieces);
        Self {
            tokens,
            targets,
            marked: vec![false; count],
        }
    }
}
