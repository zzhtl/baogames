//! 坐标从左上角开始。对局、教学与电脑共用同一份合法着法。
use super::{chess::Chess, go::Go, halma::Halma, junqi::Junqi, reversi::Reversi, xiangqi::Xiangqi};
use crate::game::model::{GameKind, GoSize};
use cozy_chess::Piece;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Side {
    First,
    Second,
}
impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }
    pub fn sign(self) -> i32 {
        if self == Self::First { 1 } else { -1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Pos(pub i8, pub i8);
impl Pos {
    pub fn offset(self, dx: i8, dy: i8) -> Self {
        Self(self.0 + dx, self.1 + dy)
    }
    pub fn inside(self, w: i8, h: i8) -> bool {
        (0..w).contains(&self.0) && (0..h).contains(&self.1)
    }
}

pub(super) fn points(w: i8, h: i8) -> impl Iterator<Item = Pos> {
    (0..h).flat_map(move |y| (0..w).map(move |x| Pos(x, y)))
}
pub(super) const ORTHO: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub(super) const AROUND: [(i8, i8); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct Grid<T, const W: usize, const H: usize>([[Option<T>; W]; H]);
impl<T: Copy, const W: usize, const H: usize> Default for Grid<T, W, H> {
    fn default() -> Self {
        Self([[None; W]; H])
    }
}
impl<T: Copy, const W: usize, const H: usize> Grid<T, W, H> {
    pub fn get(&self, p: Pos) -> Option<T> {
        self.0
            .get(p.1 as usize)?
            .get(p.0 as usize)
            .copied()
            .flatten()
    }
    pub fn set(&mut self, p: Pos, value: Option<T>) {
        self.0[p.1 as usize][p.0 as usize] = value;
    }
    pub fn slide(&mut self, from: Pos, to: Pos) {
        self.set(to, self.get(from));
        self.set(from, None);
    }
    pub fn occupied(&self) -> impl Iterator<Item = (Pos, T)> + '_ {
        self.0.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, v)| v.map(|v| (Pos(x as i8, y as i8), v)))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Play {
    Place(Pos),
    Slide(Pos, Pos),
    Promote(Pos, Pos, Piece),
    Pass,
}
impl Play {
    pub fn from(self) -> Option<Pos> {
        match self {
            Self::Slide(p, _) | Self::Promote(p, _, _) => Some(p),
            _ => None,
        }
    }
    pub fn to(self) -> Option<Pos> {
        match self {
            Self::Place(p) | Self::Slide(_, p) | Self::Promote(_, p, _) => Some(p),
            Self::Pass => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Win(Side),
    Draw,
}

#[derive(Clone)]
pub(super) enum Game {
    Xiangqi(Xiangqi),
    Go(Box<Go>),
    Junqi(Junqi),
    Chess(Chess),
    Halma(Box<Halma>),
    Reversi(Reversi),
}

#[derive(Clone)]
pub(super) struct Position {
    pub game: Game,
    pub turn: Side,
    // 象棋、军棋与跳棋的重复局面；第二项记录走完这步是否将军。
    history: Vec<(u64, bool)>,
}
impl Position {
    pub fn new(kind: GameKind, go_size: GoSize) -> Self {
        Self::from_game(match kind {
            GameKind::Xiangqi => Game::Xiangqi(Xiangqi::new()),
            GameKind::Go => Game::Go(Box::new(Go::new(go_size))),
            GameKind::Junqi => Game::Junqi(Junqi::new()),
            GameKind::Chess => Game::Chess(Chess::default()),
            GameKind::ChineseCheckers => Game::Halma(Box::new(Halma::new())),
            GameKind::Reversi => Game::Reversi(Reversi::new()),
            _ => unreachable!("只有棋类游戏使用对弈棋盘"),
        })
    }
    pub fn from_game(game: Game) -> Self {
        let mut pos = Self {
            game,
            turn: Side::First,
            history: Vec::new(),
        };
        if let Some(key) = pos.repetition_key() {
            pos.history.push((key, false));
        }
        pos
    }
    pub fn dimensions(&self) -> (i8, i8) {
        match self.game {
            Game::Xiangqi(_) => (9, 10),
            Game::Go(ref g) => (g.size.lines(), g.size.lines()),
            Game::Junqi(_) => (5, 12),
            Game::Halma(_) => (25, 17),
            Game::Chess(_) | Game::Reversi(_) => (8, 8),
        }
    }
    pub fn valid(&self, p: Pos) -> bool {
        let (w, h) = self.dimensions();
        p.inside(w, h) && (!matches!(self.game, Game::Halma(_)) || Halma::valid(p))
    }
    pub fn piece(&self, p: Pos) -> Option<(Side, &'static str)> {
        match &self.game {
            Game::Xiangqi(g) => g.cells.get(p).map(|(s, m)| (s, m.label(s))),
            Game::Go(g) => g.at(p).map(|s| (s, "")),
            Game::Junqi(g) => g.cells.get(p).map(|(s, r)| (s, r.label())),
            Game::Chess(g) => g.piece(p),
            Game::Halma(g) => g.cells.get(p).map(|s| (s, "")),
            Game::Reversi(g) => g.cells.get(p).map(|s| (s, "")),
        }
    }
    pub fn legal(&self) -> Vec<Play> {
        match &self.game {
            Game::Xiangqi(g) => g.legal(self.turn),
            Game::Go(g) => g.legal(self.turn),
            Game::Junqi(g) => g.legal(self.turn),
            Game::Chess(g) => g.legal(),
            Game::Halma(g) => g.legal(self.turn),
            Game::Reversi(g) => g.legal(self.turn),
        }
    }
    /// 只提交从当前 legal() 取得的着法。
    pub fn play(&mut self, mv: Play) {
        match &mut self.game {
            Game::Xiangqi(g) => g.play(mv),
            Game::Go(g) => g.play(self.turn, mv),
            Game::Junqi(g) => g.play(mv),
            Game::Chess(g) => g.play(mv),
            Game::Halma(g) => {
                if let Play::Slide(a, b) = mv {
                    g.cells.slide(a, b);
                }
            }
            Game::Reversi(g) => g.play(self.turn, mv),
        }
        self.turn = self.turn.other();
        if let Some(key) = self.repetition_key() {
            self.history.push((key, self.in_check()));
        }
    }
    fn repetition_key(&self) -> Option<u64> {
        let mut h = DefaultHasher::new();
        match &self.game {
            Game::Xiangqi(g) => g.cells.hash(&mut h),
            Game::Junqi(g) => g.cells.hash(&mut h),
            Game::Halma(g) => g.cells.hash(&mut h),
            _ => return None,
        }
        self.turn.hash(&mut h);
        Some(h.finish())
    }
    pub fn in_check(&self) -> bool {
        match &self.game {
            Game::Xiangqi(g) => g.in_check(self.turn),
            Game::Chess(g) => !g.board.checkers().is_empty(),
            _ => false,
        }
    }
    pub fn outcome(&self, legal: &[Play]) -> Option<Outcome> {
        match &self.game {
            Game::Chess(g) => return g.outcome(self.turn, legal.is_empty()),
            Game::Go(g) => return g.finished().then(|| g.count().winner()),
            Game::Reversi(g) if legal.is_empty() => return Some(g.result()),
            Game::Junqi(g) if !g.has_flag(self.turn) => {
                return Some(Outcome::Win(self.turn.other()));
            }
            Game::Halma(g) if g.home(self.turn.other()) => {
                return Some(Outcome::Win(self.turn.other()));
            }
            _ => {}
        }
        if legal.is_empty() {
            return Some(Outcome::Win(self.turn.other()));
        }
        if let Some(&(key, _)) = self.history.last()
            && let Some((start, _)) = self
                .history
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, h)| h.0 == key)
                .nth(3)
        {
            if matches!(self.game, Game::Xiangqi(_)) {
                let cycle = &self.history[start + 1..];
                let own_checks = cycle.iter().step_by(2).all(|h| h.1);
                let other_checks = cycle.iter().skip(1).step_by(2).all(|h| h.1);
                if own_checks != other_checks {
                    return Some(Outcome::Win(if own_checks {
                        self.turn.other()
                    } else {
                        self.turn
                    }));
                }
            }
            return Some(Outcome::Draw);
        }
        None
    }
    /// 正数有利于先手，供所有搜索层使用相同的视角。
    pub fn evaluation(&self) -> i32 {
        match &self.game {
            Game::Xiangqi(g) => g.score(),
            Game::Go(g) => g.score(),
            Game::Junqi(g) => g.score(),
            Game::Chess(g) => g.score(),
            Game::Halma(g) => g.score(),
            Game::Reversi(g) => g.score(),
        }
    }
}
