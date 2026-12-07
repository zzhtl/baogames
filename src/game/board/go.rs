//! 每行预留一个边界位，十九路和九路共用连通块、气、提子和数子规则。
use super::rules::*;
use crate::game::model::GoSize;
use bnum::types::U512 as Points;
use std::sync::Arc;

const STRIDE: u32 = 20;
const EMPTY: Points = Points::MIN;

const fn index(p: Pos) -> u32 {
    p.1 as u32 * STRIDE + p.0 as u32
}
const fn bit(p: Pos) -> Points {
    Points::power_of_two(index(p))
}
fn first(set: Points) -> Points {
    Points::power_of_two(set.trailing_zeros())
}
const fn mask(lines: u32) -> Points {
    let row = Points::power_of_two(lines).wrapping_sub(Points::power_of_two(0));
    let mut board = EMPTY;
    let mut y = 0;
    while y < lines {
        board = board.bitor(row.wrapping_shl(y * STRIDE));
        y += 1;
    }
    board
}
const STANDARD: Points = mask(19);
const SMALL: Points = mask(9);

pub(super) fn stars(size: GoSize) -> &'static [Pos] {
    match size {
        GoSize::Nineteen => &[
            Pos(3, 3),
            Pos(9, 3),
            Pos(15, 3),
            Pos(3, 9),
            Pos(9, 9),
            Pos(15, 9),
            Pos(3, 15),
            Pos(9, 15),
            Pos(15, 15),
        ],
        GoSize::Nine => &[Pos(2, 2), Pos(6, 2), Pos(4, 4), Pos(2, 6), Pos(6, 6)],
    }
}

const fn corner(cx: i8, cy: i8) -> Points {
    let mut area = EMPTY;
    let mut y = cy - 1;
    while y <= cy + 1 {
        let mut x = cx - 1;
        while x <= cx + 1 {
            area = area.bitor(bit(Pos(x, y)));
            x += 1;
        }
        y += 1;
    }
    area
}
const CORNERS: [Points; 4] = [corner(3, 3), corner(15, 3), corner(3, 15), corner(15, 15)];

/// 历史沿搜索分支共享；比较完整黑白盘面来判全局同形。
struct History {
    stones: [Points; 2],
    earlier: Option<Arc<History>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Playing,
    Passed,
    Review { reviewer: Side, agreed_once: bool },
    Finished,
}

#[derive(Clone)]
pub(super) struct Go {
    pub size: GoSize,
    stones: [Points; 2],
    past: Option<Arc<History>>,
    ever_occupied: Points,
    phase: Phase,
    dead: Points,
    pub captures: [u32; 2],
}

/// owned 包含盘上活子及其单独围住的空点，共同空点各分一半。
pub(super) struct Count {
    owned: [Points; 2],
    pub shared: u32,
}
impl Count {
    pub fn owner(&self, p: Pos) -> Option<Side> {
        [Side::First, Side::Second]
            .into_iter()
            .find(|&s| self.owned[s as usize].bit(index(p)))
    }
    pub fn before_komi(&self, side: Side) -> f32 {
        self.owned[side as usize].count_ones() as f32 + self.shared as f32 * 0.5
    }
    /// 单方数子与归本数的差，用四分之一子表示，正数黑胜。
    pub fn lead_quarters(&self) -> i32 {
        let [black, white] = self.owned.map(|p| p.count_ones() as i32);
        (black - white) * 2 - 15
    }
    pub fn winner(&self) -> Outcome {
        Outcome::Win(if self.lead_quarters() > 0 {
            Side::First
        } else {
            Side::Second
        })
    }
}

impl Go {
    pub fn new(size: GoSize) -> Self {
        Self {
            size,
            stones: [EMPTY; 2],
            past: None,
            ever_occupied: EMPTY,
            phase: Phase::Playing,
            dead: EMPTY,
            captures: [0; 2],
        }
    }
    pub fn layout(size: GoSize, black: &[Pos], white: &[Pos]) -> Self {
        let mut g = Self::new(size);
        for (i, stones) in [black, white].into_iter().enumerate() {
            for &p in stones {
                g.stones[i] |= bit(p);
            }
        }
        g.ever_occupied = g.stones[0] | g.stones[1];
        g
    }
    fn mask(&self) -> Points {
        match self.size {
            GoSize::Nineteen => STANDARD,
            GoSize::Nine => SMALL,
        }
    }
    fn neighbors(&self, stones: Points) -> Points {
        ((stones >> 1_u32) | (stones << 1_u32) | (stones >> STRIDE) | (stones << STRIDE))
            & self.mask()
    }
    fn group(&self, seed: Points, stones: Points) -> Points {
        let mut group = seed;
        loop {
            let next = group | (self.neighbors(group) & stones);
            if next == group {
                return group;
            }
            group = next;
        }
    }
    pub fn at(&self, p: Pos) -> Option<Side> {
        let n = self.size.lines();
        if !p.inside(n, n) {
            return None;
        }
        [Side::First, Side::Second]
            .into_iter()
            .find(|&s| self.stones[s as usize].bit(index(p)))
    }
    fn repeated(&self, next: &[Points; 2]) -> bool {
        let mut past = self.past.as_deref();
        while let Some(old) = past {
            if old.stones == *next {
                return true;
            }
            past = old.earlier.as_deref();
        }
        false
    }
    fn placed(&self, side: Side, p: Pos) -> Option<[Points; 2]> {
        let point = bit(p);
        let occupied = self.stones[0] | self.stones[1];
        if !(occupied & point).is_zero() {
            return None;
        }
        let (own, opp) = (side as usize, side.other() as usize);
        let empty = self.mask() & !(occupied | point);
        let mut next = self.stones;
        next[own] |= point;
        let neighbors = self.neighbors(point);
        let mut enemies = neighbors & next[opp];
        while !enemies.is_zero() {
            let chain = self.group(first(enemies), next[opp]);
            if (self.neighbors(chain) & empty).is_zero() {
                next[opp] &= !chain;
            }
            enemies &= !chain;
        }
        // 紧邻空点或刚刚提过子就一定有气，只有其余落子需要查整块的气。
        if (neighbors & empty).is_zero()
            && next[opp] == self.stones[opp]
            && (self.neighbors(self.group(point, next[own])) & empty).is_zero()
        {
            return None;
        }
        if !(self.ever_occupied & point).is_zero() && self.repeated(&next) {
            return None;
        }
        Some(next)
    }
    pub fn legal(&self, side: Side) -> Vec<Play> {
        if !matches!(self.phase, Phase::Playing | Phase::Passed) {
            return vec![];
        }
        let n = self.size.lines();
        points(n, n)
            .filter(|&p| self.placed(side, p).is_some())
            .map(Play::Place)
            .chain([Play::Pass])
            .collect()
    }
    pub fn play(&mut self, side: Side, mv: Play) {
        match mv {
            Play::Place(p) => {
                let next = self.placed(side, p).expect("落点已通过气和全局同形检查");
                let opp = side.other() as usize;
                self.captures[side as usize] += (self.stones[opp] & !next[opp]).count_ones();
                self.past = Some(Arc::new(History {
                    stones: self.stones,
                    earlier: self.past.take(),
                }));
                self.ever_occupied |= bit(p);
                self.stones = next;
                self.phase = Phase::Playing;
            }
            Play::Pass if self.phase == Phase::Passed => {
                self.phase = Phase::Review {
                    reviewer: side.other(),
                    agreed_once: false,
                };
            }
            Play::Pass => self.phase = Phase::Passed,
            _ => unreachable!("围棋只允许落子和停着"),
        }
    }
    pub fn last_passed(&self) -> bool {
        self.phase == Phase::Passed
    }
    pub fn reviewer(&self) -> Option<Side> {
        if let Phase::Review { reviewer, .. } = self.phase {
            Some(reviewer)
        } else {
            None
        }
    }
    pub fn finished(&self) -> bool {
        self.phase == Phase::Finished
    }
    pub fn marked(&self, p: Pos) -> bool {
        self.dead.bit(index(p))
    }
    pub fn toggle_group(&mut self, p: Pos) {
        let (Some(reviewer), Some(side)) = (self.reviewer(), self.at(p)) else {
            return;
        };
        self.dead ^= self.group(bit(p), self.stones[side as usize]);
        self.phase = Phase::Review {
            reviewer,
            agreed_once: false,
        };
    }
    fn capturable_now(&self, p: Pos, side: Side) -> bool {
        let group = self.group(bit(p), self.stones[side as usize]);
        let liberties = self.neighbors(group) & !(self.stones[0] | self.stones[1]);
        if liberties.count_ones() != 1 {
            return false;
        }
        let i = liberties.trailing_zeros();
        self.placed(side.other(), Pos((i % STRIDE) as i8, (i / STRIDE) as i8))
            .is_some()
    }
    /// 只认能实际验证的死棋：即使先给被打吃的一方走一手，仍可立即合法提掉。
    /// 更复杂的死活允许在原局走清，双活的棋块也无需猜测。
    fn trapped(&self, p: Pos, side: Side) -> bool {
        if !self.capturable_now(p, side) {
            return false;
        }
        let mut live = self.clone();
        live.resume();
        live.legal(side)
            .into_iter()
            .filter(|&m| m != Play::Pass)
            .all(|defense| {
                let mut reply = live.clone();
                reply.play(side, defense);
                reply.capturable_now(p, side)
            })
    }
    pub fn disputed_by_computer(&self) -> Option<Pos> {
        for side in [Side::First, Side::Second] {
            let stones = self.stones[side as usize];
            let marked = side == Side::Second;
            let mut disputed = stones & if marked { self.dead } else { !self.dead };
            while !disputed.is_zero() {
                let i = disputed.trailing_zeros();
                let p = Pos((i % STRIDE) as i8, (i / STRIDE) as i8);
                if self.trapped(p, side) != marked {
                    return Some(p);
                }
                disputed &= !self.group(bit(p), stones);
            }
        }
        None
    }
    pub fn confirm(&mut self, local_pair: bool) {
        let Phase::Review {
            reviewer,
            agreed_once,
        } = self.phase
        else {
            return;
        };
        self.phase = if local_pair && !agreed_once {
            Phase::Review {
                reviewer: reviewer.other(),
                agreed_once: true,
            }
        } else {
            Phase::Finished
        };
    }
    pub fn resume(&mut self) {
        if self.reviewer().is_some() {
            self.dead = EMPTY;
            self.phase = Phase::Playing;
        }
    }
    pub fn count(&self) -> Count {
        let live = self.stones.map(|s| s & !self.dead);
        let mut owned = live;
        let mut empty = self.mask() & !(live[0] | live[1]);
        let mut shared = 0;
        while !empty.is_zero() {
            let region = self.group(first(empty), empty);
            let border = self.neighbors(region);
            match ((border & live[0]).is_zero(), (border & live[1]).is_zero()) {
                (false, true) => owned[0] |= region,
                (true, false) => owned[1] |= region,
                _ => shared += region.count_ones(),
            }
            empty &= !region;
        }
        Count { owned, shared }
    }
    pub fn sensible(&self, side: Side, p: Pos) -> bool {
        let cross = self.neighbors(bit(p));
        if !(cross & !self.stones[side as usize]).is_zero() {
            return true;
        }
        let diagonal = [(-1, -1), (1, -1), (-1, 1), (1, 1)].map(|(x, y)| p.offset(x, y));
        let hostiles = diagonal
            .iter()
            .filter(|&&q| self.at(q) == Some(side.other()))
            .count();
        hostiles >= if cross.count_ones() < 4 { 1 } else { 2 }
    }
    /// 在大盘上优先读打吃、救棋、接触战和未占的角，避免逐层展开 361 个交叉点。
    pub fn shortlist(&self, side: Side, moves: &mut Vec<Play>) {
        const LIMIT: usize = 24;
        if self.size != GoSize::Nineteen || moves.len() <= LIMIT {
            return;
        }
        let occupied = self.stones[0] | self.stones[1];
        let empty = self.mask() & !occupied;
        let mut priority = [0_i32; 19 * STRIDE as usize];
        for &stones in &self.stones {
            let mut rest = stones;
            while !rest.is_zero() {
                let group = self.group(first(rest), stones);
                let mut liberties = self.neighbors(group) & empty;
                let count = liberties.count_ones();
                if count <= 2 {
                    let urgency = if count == 1 { 100 } else { 15 };
                    while !liberties.is_zero() {
                        let i = liberties.trailing_zeros();
                        priority[i as usize] += urgency * group.count_ones().min(10) as i32;
                        liberties ^= Points::power_of_two(i);
                    }
                }
                rest &= !group;
            }
        }
        let own_contact = self.neighbors(self.stones[side as usize]);
        let enemy_contact = self.neighbors(self.stones[side.other() as usize]);
        let open_corners = CORNERS
            .into_iter()
            .filter(|&c| (c & occupied).is_zero())
            .fold(EMPTY, |a, b| a | b);
        moves.sort_by_cached_key(|m| {
            let Some(p) = m.to() else {
                return std::cmp::Reverse(i32::MIN);
            };
            let i = index(p);
            let edge = p.0.min(18 - p.0).min(p.1.min(18 - p.1));
            let rating = priority[i as usize]
                + 25 * i32::from(open_corners.bit(i))
                + 6 * i32::from(own_contact.bit(i))
                + 8 * i32::from(enemy_contact.bit(i))
                + match edge {
                    0 => -6,
                    2 | 3 => 3,
                    _ => 0,
                };
            std::cmp::Reverse(rating)
        });
        moves.truncate(LIMIT);
    }
    pub fn score(&self) -> i32 {
        let empty = self.mask() & !(self.stones[0] | self.stones[1]);
        let mut value = [0; 2];
        for (i, &stones) in self.stones.iter().enumerate() {
            let influence = self.neighbors(stones) & empty;
            value[i] = stones.count_ones() as i32 * 22 + influence.count_ones() as i32 * 5;
            if self.size == GoSize::Nineteen {
                for corner in CORNERS {
                    if !(stones & corner).is_zero() {
                        value[i] += 24;
                    }
                }
            }
            let mut rest = stones;
            while !rest.is_zero() {
                let chain = self.group(first(rest), stones);
                let liberties = (self.neighbors(chain) & empty).count_ones();
                if liberties <= 2 {
                    value[i] -= chain.count_ones() as i32 * if liberties == 1 { 20 } else { 6 };
                }
                rest &= !chain;
            }
        }
        value[0] - value[1]
    }
}
