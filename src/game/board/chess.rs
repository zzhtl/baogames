use super::rules::*;
use cozy_chess::{Board, Color, File, Move, Piece, Rank, Square};

pub(super) fn name(p: Piece) -> &'static str {
    match p {
        Piece::King => "王",
        Piece::Queen => "后",
        Piece::Rook => "车",
        Piece::Bishop => "象",
        Piece::Knight => "马",
        Piece::Pawn => "兵",
    }
}
fn pos(s: Square) -> Pos {
    Pos(s.file() as i8, 7 - s.rank() as i8)
}
fn square(p: Pos) -> Square {
    Square::new(File::index(p.0 as usize), Rank::index((7 - p.1) as usize))
}

#[derive(Clone, Default)]
pub(super) struct Chess {
    pub board: Board,
    // 只保留最近一次不可逆走子之后的局面。
    history: Vec<Board>,
}
impl Chess {
    pub fn fen(fen: &str) -> Self {
        Self {
            board: fen.parse().expect("教学局面必须是合法 FEN"),
            history: vec![],
        }
    }
    pub fn role(&self, p: Pos) -> Option<Piece> {
        self.board.piece_on(square(p))
    }
    pub fn piece(&self, p: Pos) -> Option<(Side, &'static str)> {
        let sq = square(p);
        Some((
            if self.board.color_on(sq)? == Color::White {
                Side::First
            } else {
                Side::Second
            },
            name(self.board.piece_on(sq)?),
        ))
    }
    pub fn legal(&self) -> Vec<Play> {
        let mut result = Vec::new();
        self.board.generate_moves(|moves| {
            for m in moves {
                let a = pos(m.from);
                let mut b = pos(m.to);
                // 库用「王吃己方车」编码易位；界面始终选择王的最终落点。
                if self.board.color_on(m.to) == Some(self.board.side_to_move()) {
                    b.0 = if b.0 > a.0 { 6 } else { 2 };
                }
                result.push(match m.promotion {
                    Some(p) => Play::Promote(a, b, p),
                    None => Play::Slide(a, b),
                });
            }
            false
        });
        result
    }
    pub fn play(&mut self, mv: Play) {
        let (a, mut b, promotion) = match mv {
            Play::Slide(a, b) => (a, b, None),
            Play::Promote(a, b, p) => (a, b, Some(p)),
            _ => return,
        };
        let from = square(a);
        if self.board.piece_on(from) == Some(Piece::King) && (a.0 - b.0).abs() == 2 {
            b.0 = if b.0 == 6 { 7 } else { 0 };
        }
        self.history.push(self.board.clone());
        self.board.play_unchecked(Move {
            from,
            to: square(b),
            promotion,
        });
        if self.board.halfmove_clock() == 0 {
            self.history.clear();
        }
    }
    pub fn outcome(&self, turn: Side, stuck: bool) -> Option<Outcome> {
        if stuck {
            return Some(if self.board.checkers().is_empty() {
                Outcome::Draw
            } else {
                Outcome::Win(turn.other())
            });
        }
        if self.board.halfmove_clock() >= 100
            || self
                .history
                .iter()
                .rev()
                .filter(|b| b.same_position(&self.board))
                .take(2)
                .count()
                == 2
        {
            return Some(Outcome::Draw);
        }
        let minors = self.board.pieces(Piece::Bishop) | self.board.pieces(Piece::Knight);
        if (self.board.occupied() - self.board.pieces(Piece::King) - minors).is_empty() {
            let bishops = self.board.pieces(Piece::Bishop);
            if minors.len() <= 1
                || (minors == bishops
                    && (bishops.0 & 0x55aa55aa55aa55aa == 0 || bishops.0 & 0xaa55aa55aa55aa55 == 0))
            {
                return Some(Outcome::Draw);
            }
        }
        None
    }
    pub fn score(&self) -> i32 {
        let mut value = 0;
        for color in [Color::White, Color::Black] {
            let sign = if color == Color::White { 1 } else { -1 };
            for piece in Piece::ALL {
                for sq in self.board.colored_pieces(color, piece) {
                    let p = pos(sq);
                    let center = i32::from(p.0.min(7 - p.0) + p.1.min(7 - p.1));
                    let advance = i32::from(if sign == 1 { 7 - p.1 } else { p.1 });
                    value += sign
                        * match piece {
                            Piece::King => -center * 3,
                            Piece::Queen => 900 + center,
                            Piece::Rook => 500 + advance * 2,
                            Piece::Bishop => 325 + center * 3,
                            Piece::Knight => 310 + center * 6,
                            Piece::Pawn => 100 + advance * 5 + center * 2,
                        };
                }
            }
        }
        value
    }
}
