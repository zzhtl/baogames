//! 简单随机走子；其余档从局面估值逐渐增加对对手应手的搜索。
use super::rules::*;
use crate::game::model::Difficulty;
use rand::{Rng, seq::SliceRandom};

const WIN: i32 = 100_000;
fn candidates(pos: &Position, mut moves: Vec<Play>) -> Vec<Play> {
    if let Game::Go(g) = &pos.game {
        if g.last_passed() && g.count().winner() == Outcome::Win(pos.turn) {
            return vec![Play::Pass];
        }
        moves.retain(|m| m.to().is_some_and(|p| g.sensible(pos.turn, p)));
        if moves.is_empty() {
            moves.push(Play::Pass);
        }
    }
    moves
}
fn terminal(outcome: Outcome, turn: Side, depth: u8) -> i32 {
    match outcome {
        Outcome::Draw => 0,
        Outcome::Win(w) if w == turn => WIN + i32::from(depth),
        Outcome::Win(_) => -WIN - i32::from(depth),
    }
}

fn ordered(pos: &Position, mut moves: Vec<Play>) -> Vec<(i32, Play, Position)> {
    if let Game::Go(g) = &pos.game {
        g.shortlist(pos.turn, &mut moves);
    }
    let mut choices: Vec<_> = moves
        .into_iter()
        .map(|m| {
            let mut child = pos.clone();
            child.play(m);
            // 即使普通估值较低，将死和最后一颗珠子到家也应优先进入搜索。
            let wins = match &child.game {
                Game::Chess(_) | Game::Xiangqi(_) => child.in_check() && child.legal().is_empty(),
                Game::Halma(g) => g.home(pos.turn),
                Game::Junqi(g) => !g.has_flag(child.turn),
                _ => false,
            };
            let value = if wins {
                WIN
            } else {
                pos.turn.sign() * child.evaluation()
            };
            (value, m, child)
        })
        .collect();
    choices.sort_by_key(|(v, _, _)| std::cmp::Reverse(*v));
    choices
}
fn search(pos: &Position, depth: u8, width: usize, mut alpha: i32, beta: i32) -> i32 {
    if let Game::Go(g) = &pos.game {
        if g.reviewer().is_some() || g.finished() {
            return terminal(g.count().winner(), pos.turn, depth);
        }
        if depth == 0 {
            return pos.turn.sign() * g.score();
        }
    }
    let legal = pos.legal();
    if let Some(outcome) = pos.outcome(&legal) {
        return terminal(outcome, pos.turn, depth);
    }
    if depth == 0 {
        return pos.turn.sign() * pos.evaluation();
    }
    let mut best = -2 * WIN;
    for (_, _, child) in ordered(pos, candidates(pos, legal)).into_iter().take(width) {
        best = best.max(-search(&child, depth - 1, width, -beta, -alpha));
        alpha = alpha.max(best);
        if alpha >= beta {
            break;
        }
    }
    best
}
pub(super) fn choose(pos: &Position, level: Difficulty, rng: &mut impl Rng) -> Option<Play> {
    let legal = pos.legal();
    if legal.is_empty() || pos.outcome(&legal).is_some() {
        return None;
    }
    let mut moves = candidates(pos, legal);
    moves.shuffle(rng);
    if level == Difficulty::Easy || moves.len() == 1 {
        return moves.first().copied();
    }
    let (depth, width) = match level {
        Difficulty::Medium => (1, usize::MAX),
        Difficulty::Hard => (2, 8),
        Difficulty::Expert => (3, 12),
        Difficulty::Easy => unreachable!(),
    };
    let mut best = -2 * WIN;
    let mut picked = None;
    for (_, mv, child) in ordered(pos, moves).into_iter().take(width) {
        let score = -search(&child, depth - 1, width, -2 * WIN, -best);
        if score > best {
            best = score;
            picked = Some(mv);
        }
    }
    picked
}
