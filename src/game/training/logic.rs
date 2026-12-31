//! 思维练习的纯规则。生成器接收 RNG，便于固定种子验证可解性。
use super::activities::{FishFocus, FruitSort, Pipes, Shadows, Shells, StarTrail};
use super::blocks::Blocks;
use rand::{Rng, seq::SliceRandom};

use crate::game::model::{AgeTier, GameKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Move(i32, i32),
    Pick(usize),
    Primary,
    Secondary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Quiet,
    Changed,
    Solved,
    Mistake(&'static str),
}

#[derive(Clone, Debug)]
pub(super) struct Pattern {
    pub sequence: Vec<u8>,
    pub options: Vec<u8>,
    pub answer: u8,
    pub numeric: bool,
}

#[derive(Clone, Debug)]
pub(super) struct GridRecall {
    pub n: usize,
    pub target: Vec<bool>,
    pub marked: Vec<bool>,
    pub preview: f32,
}

#[derive(Clone, Debug)]
pub(super) struct Mirror {
    pub n: usize,
    pub source: Vec<bool>,
    pub marked: Vec<bool>,
}

#[derive(Clone, Debug)]
pub(super) struct Reaction {
    pub green: bool,
    pub round_shape: bool,
    pub shape_rule: bool,
    pub remaining: f32,
}

impl Reaction {
    pub fn should_press(&self) -> bool {
        self.green && (!self.shape_rule || self.round_shape)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Balance {
    pub weights: Vec<u8>,
    pub selected: Vec<bool>,
    pub target: u16,
}

impl Balance {
    pub fn sum(&self) -> u16 {
        self.weights
            .iter()
            .zip(&self.selected)
            .filter_map(|(&w, &on)| on.then_some(w as u16))
            .sum()
    }
}

#[derive(Clone, Debug)]
pub(super) struct Hanoi {
    pub disks: usize,
    pub towers: [Vec<usize>; 3],
    pub held: Option<usize>,
    pub history: Vec<(usize, usize)>,
}

impl Hanoi {
    pub fn new(disks: usize) -> Self {
        Self {
            disks,
            towers: [(1..=disks).rev().collect(), vec![], vec![]],
            held: None,
            history: vec![],
        }
    }

    pub fn pick(&mut self, to: usize) -> Outcome {
        let Some(from) = self.held else {
            if self.towers[to].is_empty() {
                return Outcome::Quiet;
            }
            self.held = Some(to);
            return Outcome::Changed;
        };
        if from == to {
            self.held = None;
            return Outcome::Changed;
        }
        let Some(&disk) = self.towers[from].last() else {
            self.held = None;
            return Outcome::Quiet;
        };
        if self.towers[to].last().is_some_and(|&top| top < disk) {
            return Outcome::Mistake("大圆盘不能放在小圆盘上，再选一根柱子");
        }
        self.towers[from].pop();
        self.towers[to].push(disk);
        self.held = None;
        self.history.push((from, to));
        if self.towers[2].len() == self.disks {
            Outcome::Solved
        } else {
            Outcome::Changed
        }
    }

    pub fn undo(&mut self) {
        self.held = None;
        if let Some((from, to)) = self.history.pop()
            && let Some(disk) = self.towers[to].pop()
        {
            self.towers[from].push(disk);
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Lights {
    pub n: usize,
    pub on: Vec<bool>,
    pub history: Vec<usize>,
}

pub(super) fn toggle_cross(board: &mut [bool], n: usize, at: usize) {
    let (x, y) = ((at % n) as i32, (at / n) as i32);
    for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
        let (cx, cy) = (x + dx, y + dy);
        if cx >= 0 && cy >= 0 && cx < n as i32 && cy < n as i32 {
            let i = cy as usize * n + cx as usize;
            board[i] = !board[i];
        }
    }
}

// 枚举首行的点法。此后每亮一盏，只能按正下方的灯来熄灭它。
fn shortest_lights_solution(board: &[bool], n: usize) -> usize {
    (0..1usize << n)
        .filter_map(|first| {
            let mut on = board.to_vec();
            let mut count = 0;
            for i in 0..on.len() {
                let press = if i < n {
                    first & (1 << i) != 0
                } else {
                    on[i - n]
                };
                if press {
                    toggle_cross(&mut on, n, i);
                    count += 1;
                }
            }
            (!on.contains(&true)).then_some(count)
        })
        .min()
        .unwrap_or(usize::MAX)
}

pub(super) fn lights_board(rng: &mut impl Rng, n: usize, steps: usize) -> (Vec<bool>, Vec<usize>) {
    // 4×4 有多组等效点法，最短解最多 7 步。3×3 的解唯一。
    let steps = steps.clamp(1, if n == 4 { 7 } else { n * n });
    loop {
        let mut moves: Vec<usize> = (0..n * n).collect();
        moves.shuffle(rng);
        moves.truncate(steps);
        let mut board = vec![false; n * n];
        for &at in &moves {
            toggle_cross(&mut board, n, at);
        }
        if n != 4 || shortest_lights_solution(&board, n) == steps {
            return (board, moves);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];
    pub fn delta(self) -> (i32, i32) {
        match self {
            Self::Up => (0, -1),
            Self::Right => (1, 0),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Up => "↑",
            Self::Right => "→",
            Self::Down => "↓",
            Self::Left => "←",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Coding {
    pub n: usize,
    pub blocked: Vec<bool>,
    pub program: Vec<Direction>,
    pub robot: usize,
    pub step: usize,
    pub running: bool,
    pub clock: f32,
}

impl Coding {
    pub fn append(&mut self, direction: Direction) -> Outcome {
        if self.running {
            return Outcome::Quiet;
        }
        if self.program.len() >= self.n * 2 + 4 {
            return Outcome::Mistake("指令槽满了，先撤销多余的步骤");
        }
        self.program.push(direction);
        self.robot = 0;
        Outcome::Changed
    }

    pub fn advance(&mut self) -> Outcome {
        if !self.running {
            return Outcome::Quiet;
        }
        let Some(direction) = self.program.get(self.step) else {
            self.running = false;
            return if self.robot == self.n * self.n - 1 {
                Outcome::Solved
            } else {
                Outcome::Mistake("还没到终点，继续补充或调整指令")
            };
        };
        let (dx, dy) = direction.delta();
        let (x, y) = (
            (self.robot % self.n) as i32 + dx,
            (self.robot / self.n) as i32 + dy,
        );
        if x < 0
            || y < 0
            || x >= self.n as i32
            || y >= self.n as i32
            || self.blocked[y as usize * self.n + x as usize]
        {
            self.running = false;
            return Outcome::Mistake("撞到边界或障碍了，调整指令再试一次");
        }
        self.robot = y as usize * self.n + x as usize;
        self.step += 1;
        Outcome::Changed
    }
}

pub(super) fn coding_board(
    rng: &mut impl Rng,
    n: usize,
    density: f64,
    level: usize,
) -> (Vec<bool>, Vec<Direction>) {
    use Direction::*;
    let mut board: Vec<bool> = (0..n * n).map(|_| rng.gen_bool(density)).collect();
    let mut path = Vec::new();
    if level <= 2 {
        path.extend([Right, Down].repeat(n - 1));
        path.shuffle(rng);
    } else {
        // 先学会从中间穿过一道墙，再对准两个缺口，最后必须回走一段。
        let gaps = match level {
            3..=5 => vec![(rng.gen_range(1..n - 1), rng.gen_range(1..n - 1))],
            6..=7 => vec![(1, 1), (n - 2, n - 2)],
            _ => {
                let back = if level == 8 { 1 } else { 2 };
                let last = rng.gen_range(1..n - back - 1);
                vec![(1, last + back), (n - 2, last)]
            }
        };
        let sideways = rng.gen_bool(0.5);
        let (forward, across, back) = if sideways {
            (Right, Down, Up)
        } else {
            (Down, Right, Left)
        };
        let (mut x, mut y) = (0, 0);
        for (row, gap) in gaps {
            for col in 0..n {
                let index = if sideways {
                    col * n + row
                } else {
                    row * n + col
                };
                board[index] = true;
            }
            path.extend(std::iter::repeat_n(forward, row - y - 1));
            path.extend(std::iter::repeat_n(
                if gap > x { across } else { back },
                gap.abs_diff(x),
            ));
            path.push(forward);
            (x, y) = (gap, row);
        }
        path.extend(std::iter::repeat_n(forward, n - y - 1));
        path.extend(std::iter::repeat_n(across, n - x - 1));
    }
    board[0] = false;
    let mut at = 0;
    for dir in &path {
        let (dx, dy) = dir.delta();
        at += dy * n as i32 + dx;
        board[at as usize] = false;
    }
    (board, path)
}

#[derive(Clone, Debug)]
pub(super) struct Rotation {
    pub n: usize,
    pub target: Vec<bool>,
    pub current: Vec<bool>,
}

pub(super) fn rotate(board: &[bool], n: usize) -> Vec<bool> {
    let mut result = vec![false; n * n];
    for y in 0..n {
        for x in 0..n {
            result[x * n + n - 1 - y] = board[y * n + x];
        }
    }
    result
}

pub(super) fn reflect(board: &[bool], n: usize) -> Vec<bool> {
    (0..n * n)
        .map(|i| board[(i / n) * n + n - 1 - i % n])
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Feature {
    pub shape: u8,
    pub color: u8,
}

#[derive(Clone, Debug)]
pub(super) struct Detective {
    pub cols: usize,
    pub rows: usize,
    pub target: Feature,
    pub items: Vec<Feature>,
    pub found: Vec<bool>,
}

#[derive(Clone, Debug)]
pub(super) enum Challenge {
    Pattern(Pattern),
    Flash(GridRecall),
    Mirror(Mirror),
    Reaction(Reaction),
    Balance(Balance),
    Hanoi(Hanoi),
    Lights(Lights),
    Coding(Coding),
    Rotation(Rotation),
    Detective(Detective),
    StarTrail(StarTrail),
    Pipes(Pipes),
    Shells(Shells),
    FishFocus(FishFocus),
    FruitSort(FruitSort),
    Shadows(Shadows),
    Blocks(Blocks),
}

fn random_cells(rng: &mut impl Rng, n: usize, count: usize) -> Vec<bool> {
    let mut indices: Vec<usize> = (0..n * n).collect();
    indices.shuffle(rng);
    let mut board = vec![false; n * n];
    for &i in indices.iter().take(count) {
        board[i] = true;
    }
    board
}

fn pattern(rng: &mut impl Rng, junior: bool, level: usize) -> Pattern {
    let mut terms: Vec<u8> = if junior {
        // 至少展示两个周期，避免只看到 A B A 就要猜是 AB 还是 ABA。
        let unit: &[usize] = match level {
            1..=2 => &[0, 1],
            3 => &[0, 1, 2],
            4 => &[0, 0, 1],
            5 => &[0, 0, 1, 1],
            6 => &[0, 1, 0, 2],
            7 => &[0, 1, 2, 3],
            8 => &[0, 0, 1, 2],
            9 => &[0, 1, 2, 1, 0],
            _ => &[0, 1, 1, 2, 3],
        };
        let mut symbols = [0, 1, 2, 3];
        symbols.shuffle(rng);
        let start = rng.gen_range(0..unit.len());
        let shown = (unit.len() * 2 + rng.gen_range(0..=2)).max(5);
        (start..=start + shown)
            .map(|i| symbols[unit[i % unit.len()]])
            .collect()
    } else {
        let base = rng.gen_range(2u8..=9);
        let step = rng.gen_range(2u8..=5);
        let count = if level >= 7 { 7 } else { 5 };
        (0..=count)
            .map(|i| match level {
                1 => base + i,
                2 => base + i * 2,
                3 => base + i * step,
                4 => base + (count - i) * step,
                5 => base + i * step + i / 2,
                6 => base + i * (i + 1) / 2,
                7 => base + i / 2 * step + (i % 2) * (step + 1),
                8 => base + i / 2 * step + (i % 2) * 20,
                9 => base + i * (i + 1) / 2 + i,
                _ => {
                    if i % 2 == 0 {
                        base + i / 2 * step
                    } else {
                        base + 30 - i / 2 * step
                    }
                }
            })
            .collect()
    };
    let answer = terms.pop().expect("每题有下一项");
    let mut options = if junior {
        vec![0, 1, 2, 3]
    } else {
        let mut others: Vec<_> = (answer.saturating_sub(5)..=answer + 5)
            .filter(|&n| n != answer)
            .collect();
        others.shuffle(rng);
        others.truncate(3);
        others.push(answer);
        others
    };
    options.shuffle(rng);
    Pattern {
        sequence: terms,
        options,
        answer,
        numeric: !junior,
    }
}

// 每个砝码只能拿一次。按真正需要的最少件数出题，允许同一目标有多种配法。
fn balance_target(weights: &[u8], pieces: usize, rng: &mut impl Rng) -> u16 {
    let sum: usize = weights.iter().map(|&w| w as usize).sum();
    let mut fewest = vec![weights.len() + 1; sum + 1];
    fewest[0] = 0;
    for &w in weights {
        let w = w as usize;
        for target in (w..=sum).rev() {
            fewest[target] = fewest[target].min(fewest[target - w] + 1);
        }
    }
    let targets: Vec<_> = fewest
        .iter()
        .enumerate()
        .filter_map(|(i, &n)| (n == pieces).then_some(i as u16))
        .collect();
    // 最重的 pieces 个砝码之和一定无法用更少的砝码凑出。
    *targets.choose(rng).expect("砝码数量足够")
}

impl Challenge {
    pub fn new(kind: GameKind, level: u8, age: AgeTier, rng: &mut impl Rng) -> Self {
        let junior = age.is_junior();
        let level = level.clamp(1, 10) as usize;
        match kind {
            GameKind::Pattern => Self::Pattern(pattern(rng, junior, level)),
            GameKind::FlashGrid => {
                let n = if junior { 3 } else { 4 };
                let count = if junior { 3 + level / 4 } else { 4 + level / 2 };
                Self::Flash(GridRecall {
                    n,
                    target: random_cells(rng, n, count),
                    marked: vec![false; n * n],
                    preview: if junior {
                        4.5
                    } else {
                        3.2 - level as f32 * 0.08
                    },
                })
            }
            GameKind::Mirror => {
                let n = if junior {
                    3 + usize::from(level >= 8)
                } else {
                    4 + usize::from(level >= 6)
                };
                let source = loop {
                    let board = random_cells(rng, n, n + level / 3);
                    if reflect(&board, n) != board {
                        break board;
                    }
                };
                Self::Mirror(Mirror {
                    n,
                    source,
                    marked: vec![false; n * n],
                })
            }
            GameKind::GoNoGo => Self::Reaction(Reaction {
                green: rng.gen_bool(0.6),
                round_shape: rng.gen_bool(0.7),
                shape_rule: !junior && level >= 6,
                remaining: if junior {
                    2.8
                } else {
                    2.0 - level as f32 * 0.07
                },
            }),
            GameKind::Balance => {
                let count = if junior { 6 } else { 8 };
                let limit = if junior {
                    4 + level as u8 / 4
                } else {
                    8 + level as u8
                };
                let mut weights = vec![1, 2, limit];
                weights.extend((3..count).map(|_| rng.gen_range(1..=limit)));
                weights.shuffle(rng);
                let pieces = if junior {
                    2 + usize::from(level >= 4) + usize::from(level >= 8)
                } else {
                    2 + usize::from(level >= 2) + usize::from(level >= 5) + usize::from(level >= 8)
                };
                let target = balance_target(&weights, pieces, rng);
                Self::Balance(Balance {
                    weights,
                    selected: vec![false; count],
                    target,
                })
            }
            GameKind::Hanoi => Self::Hanoi(Hanoi::new(if junior {
                2 + usize::from(level >= 4) + usize::from(level >= 8)
            } else {
                3 + level / 4
            })),
            GameKind::LightsOut => {
                let n = if junior || level < 5 { 3 } else { 4 };
                let steps = if junior { 1 + level / 2 } else { 2 + level / 2 };
                let (on, _) = lights_board(rng, n, steps);
                Self::Lights(Lights {
                    n,
                    on,
                    history: vec![],
                })
            }
            GameKind::Coding => {
                let n = if junior {
                    4 + usize::from(level >= 6)
                } else {
                    5 + usize::from(level >= 5)
                };
                let (blocked, _) = coding_board(rng, n, if junior { 0.25 } else { 0.40 }, level);
                Self::Coding(Coding {
                    n,
                    blocked,
                    program: vec![],
                    robot: 0,
                    step: 0,
                    running: false,
                    clock: 0.0,
                })
            }
            GameKind::Rotation => {
                let n = if junior { 3 } else { 4 };
                let target = loop {
                    let board = random_cells(rng, n, n + 1 + level / 4);
                    let turn = rotate(&board, n);
                    if turn != board && rotate(&turn, n) != board {
                        break board;
                    }
                };
                let mut current = target.clone();
                for _ in 0..rng.gen_range(1..=3) {
                    current = rotate(&current, n);
                }
                Self::Rotation(Rotation { n, target, current })
            }
            GameKind::Detective => {
                let (cols, rows, colors, shapes) = if junior { (4, 3, 2, 2) } else { (6, 4, 3, 4) };
                let target = Feature {
                    shape: rng.gen_range(0..shapes),
                    color: rng.gen_range(0..colors),
                };
                let targets = if junior { 3 + level / 5 } else { 5 + level / 4 };
                let mut items = vec![target; targets];
                while items.len() < cols * rows {
                    let item = Feature {
                        shape: rng.gen_range(0..shapes),
                        color: rng.gen_range(0..colors),
                    };
                    if item != target {
                        items.push(item);
                    }
                }
                items.shuffle(rng);
                Self::Detective(Detective {
                    cols,
                    rows,
                    target,
                    items,
                    found: vec![false; cols * rows],
                })
            }
            GameKind::StarTrail => Self::StarTrail(StarTrail::new(junior, level, rng)),
            GameKind::Pipes => Self::Pipes(Pipes::new(junior, level, rng)),
            GameKind::Shells => Self::Shells(Shells::new(junior, level, rng)),
            GameKind::FishFocus => Self::FishFocus(FishFocus::new(junior, level, rng)),
            GameKind::FruitSort => Self::FruitSort(FruitSort::new(junior, level, rng)),
            GameKind::Shadows => Self::Shadows(Shadows::new(junior, level, rng)),
            GameKind::Blocks => Self::Blocks(Blocks::new(junior, level, rng)),
            _ => unreachable!("only training games construct a challenge"),
        }
    }

    pub fn next_round(&self, kind: GameKind, level: u8, age: AgeTier, rng: &mut impl Rng) -> Self {
        let mut next = Self::new(kind, level, age, rng);
        if let (Self::FishFocus(previous), Self::FishFocus(school)) = (self, &mut next) {
            school.vary_from(previous);
        }
        next
    }

    pub fn dimensions(&self) -> (usize, usize) {
        match self {
            Self::Pattern(_) => (4, 1),
            Self::Flash(g) => (g.n, g.n),
            Self::Mirror(g) => (g.n, g.n),
            Self::Balance(g) => (g.weights.len() / 2, 2),
            Self::Hanoi(_) => (3, 1),
            Self::Lights(g) => (g.n, g.n),
            Self::Detective(g) => (g.cols, g.rows),
            Self::StarTrail(g) => (g.n, g.n),
            Self::Pipes(g) => (g.n, g.n),
            Self::Shells(g) => (g.count, 1),
            Self::FishFocus(g) => (g.choices.len(), 1),
            Self::FruitSort(g) => (g.baskets.len(), 1),
            Self::Shadows(g) => (g.tokens.len() / 2, 2),
            Self::Blocks(g) => (g.n, g.n),
            _ => (1, 1),
        }
    }

    pub fn initial_cursor(&self) -> usize {
        match self {
            Self::Pipes(g) => g.start,
            Self::FruitSort(g) => g
                .baskets
                .iter()
                .position(|basket| basket.windows(2).any(|pair| pair[0] != pair[1]))
                .unwrap_or(0),
            _ => 0,
        }
    }

    pub fn countdown(&self) -> u32 {
        match self {
            Self::Flash(g) => g.preview.ceil() as u32,
            Self::Reaction(g) => g.remaining.ceil() as u32,
            _ => 0,
        }
    }

    pub fn tick(&mut self, dt: f32) -> Outcome {
        match self {
            Self::Shells(g) => g.tick(dt),
            Self::Flash(g) if g.preview > 0.0 => {
                g.preview = (g.preview - dt).max(0.0);
                if g.preview == 0.0 {
                    Outcome::Changed
                } else {
                    Outcome::Quiet
                }
            }
            Self::Reaction(g) => {
                g.remaining = (g.remaining - dt).max(0.0);
                if g.remaining > 0.0 {
                    Outcome::Quiet
                } else if g.should_press() {
                    Outcome::Mistake("绿灯要及时按下，下次再试")
                } else {
                    Outcome::Solved
                }
            }
            Self::Coding(g) if g.running => {
                g.clock -= dt;
                if g.clock > 0.0 {
                    return Outcome::Quiet;
                }
                g.clock = 0.35;
                g.advance()
            }
            _ => Outcome::Quiet,
        }
    }

    pub fn act(&mut self, action: Action, cursor: &mut usize) -> Outcome {
        if let Self::Blocks(g) = self {
            return g.act(action, cursor);
        }
        if let Self::Shells(g) = self
            && g.watching()
            && action != Action::Secondary
        {
            return Outcome::Quiet;
        }
        match action {
            Action::Move(dx, dy) => {
                if let Self::StarTrail(g) = self {
                    return g.act(action);
                }
                if let Self::FishFocus(g) = self {
                    let Some(i) = g.choices.iter().position(|d| d.delta() == (dx, dy)) else {
                        return Outcome::Quiet;
                    };
                    *cursor = i;
                    return Outcome::Changed;
                }
                if let Self::Coding(g) = self {
                    return g.append(if dx > 0 {
                        Direction::Right
                    } else if dx < 0 {
                        Direction::Left
                    } else if dy > 0 {
                        Direction::Down
                    } else {
                        Direction::Up
                    });
                }
                if let Self::Rotation(g) = self {
                    for _ in 0..if dx < 0 { 3 } else { 1 } {
                        g.current = rotate(&g.current, g.n);
                    }
                    return Outcome::Changed;
                }
                let (cols, rows) = self.dimensions();
                let x = (*cursor % cols) as i32;
                let y = (*cursor / cols) as i32;
                *cursor = (y + dy).clamp(0, rows as i32 - 1) as usize * cols
                    + (x + dx).clamp(0, cols as i32 - 1) as usize;
                return Outcome::Changed;
            }
            Action::Pick(index) => {
                if let Self::Coding(g) = self {
                    return Direction::ALL
                        .get(index)
                        .map_or(Outcome::Quiet, |&dir| g.append(dir));
                }
                if matches!(self, Self::Rotation(_)) {
                    return self.act(Action::Move(if index == 0 { -1 } else { 1 }, 0), cursor);
                }
                let (cols, rows) = self.dimensions();
                if index >= cols * rows {
                    return Outcome::Quiet;
                }
                if matches!(self, Self::Pipes(g) if g.cells[index].is_none()) {
                    return Outcome::Quiet;
                }
                *cursor = index;
            }
            _ => {}
        }
        let primary = action != Action::Secondary;
        match self {
            Self::StarTrail(g) => g.act(action),
            Self::Pipes(g) => g.twist(*cursor, primary),
            Self::Shells(g) => g.pick(*cursor, !primary),
            Self::FishFocus(g) if primary => {
                if g.choices[*cursor] == g.fish[g.focus] {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("看看金圈里小鱼的嘴朝哪边")
                }
            }
            Self::FruitSort(g) => g.pick(*cursor, !primary),
            Self::Shadows(g) => {
                if primary {
                    g.marked[*cursor] = !g.marked[*cursor];
                    Outcome::Changed
                } else if g
                    .marked
                    .iter()
                    .enumerate()
                    .all(|(i, &on)| on == g.targets.contains(&i))
                {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("还有影子没对上，看看轮廓再选一次")
                }
            }
            Self::Pattern(g) if primary => {
                if g.options[*cursor] == g.answer {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("再观察一下相邻几项的变化")
                }
            }
            Self::Flash(g) => {
                if g.preview > 0.0 {
                    return Outcome::Quiet;
                }
                if primary {
                    g.marked[*cursor] = !g.marked[*cursor];
                    Outcome::Changed
                } else if g.marked == g.target {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("还有格子不一致，可以调整后再提交")
                }
            }
            Self::Mirror(g) => {
                if primary {
                    g.marked[*cursor] = !g.marked[*cursor];
                    Outcome::Changed
                } else if g.marked == reflect(&g.source, g.n) {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("留意每个格子离中间镜子的距离")
                }
            }
            Self::Reaction(g) if primary => {
                if g.should_press() {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("这次要等待，不用按键")
                }
            }
            Self::Balance(g) => {
                if primary {
                    g.selected[*cursor] = !g.selected[*cursor];
                    Outcome::Changed
                } else if g.sum() == g.target {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("两边还不一样，调整砝码后再提交")
                }
            }
            Self::Hanoi(g) => {
                if primary {
                    g.pick(*cursor)
                } else {
                    g.undo();
                    Outcome::Changed
                }
            }
            Self::Lights(g) => {
                if primary {
                    toggle_cross(&mut g.on, g.n, *cursor);
                    g.history.push(*cursor);
                } else if let Some(at) = g.history.pop() {
                    toggle_cross(&mut g.on, g.n, at);
                }
                if g.on.iter().all(|on| !on) {
                    Outcome::Solved
                } else {
                    Outcome::Changed
                }
            }
            Self::Coding(g) => {
                if g.running {
                    return Outcome::Quiet;
                }
                if primary {
                    if g.program.is_empty() {
                        return Outcome::Mistake("先添加方向指令，再运行机器人");
                    }
                    g.robot = 0;
                    g.step = 0;
                    g.running = true;
                    g.clock = 0.35;
                } else {
                    g.program.pop();
                    g.robot = 0;
                }
                Outcome::Changed
            }
            Self::Rotation(g) if primary => {
                if g.current == g.target {
                    Outcome::Solved
                } else {
                    Outcome::Mistake("方向还没对齐，左右旋转后再提交")
                }
            }
            Self::Detective(g) if primary => {
                if g.found[*cursor] {
                    return Outcome::Quiet;
                }
                if g.items[*cursor] != g.target {
                    return Outcome::Mistake("颜色和形状都要与目标相同");
                }
                g.found[*cursor] = true;
                if g.items
                    .iter()
                    .zip(&g.found)
                    .all(|(item, &found)| *item != g.target || found)
                {
                    Outcome::Solved
                } else {
                    Outcome::Changed
                }
            }
            _ => Outcome::Quiet,
        }
    }
}

pub(super) fn rounds(kind: GameKind, level: u8) -> u8 {
    match kind {
        GameKind::Pattern => 4 + level / 3,
        GameKind::FlashGrid => 2 + level / 5,
        GameKind::GoNoGo => 8 + level / 2,
        GameKind::Balance | GameKind::Rotation => 3,
        GameKind::Shells => 2 + level / 6,
        GameKind::FishFocus => 5 + level / 2,
        GameKind::Shadows => 3,
        _ => 1,
    }
}
