//! 每节课只有一个小目标。前三节逐步示范，最后一题先让孩子自己找。
use super::{
    chess::Chess,
    go::Go,
    halma::Halma,
    junqi::{Junqi, Rank},
    reversi::Reversi,
    rules::*,
    xiangqi::{Man, Xiangqi},
};
use crate::game::model::{GameKind, GoSize};

pub(super) const COUNT: usize = 4;

pub(super) struct Lesson {
    pub title: &'static str,
    pub prompt: &'static str,
    pub hint: &'static str,
    pub success: &'static str,
    pub answer: Play,
}
use Play::{Place, Slide};

const XIANGQI: [Lesson; COUNT] = [
    Lesson {
        title: "小车走直线",
        prompt: "点点红车，再沿直线吃掉黑卒。",
        hint: "先点红车，再点同一条线上的黑卒。",
        success: "车一路直走，吃到黑卒啦！",
        answer: Slide(Pos(0, 7), Pos(0, 4)),
    },
    Lesson {
        title: "给炮搭座桥",
        prompt: "让红炮跳过中间的兵，吃到黑马。",
        hint: "炮吃子时，中间要正好隔一颗棋子。",
        success: "中间的小兵帮炮搭了一座桥！",
        answer: Slide(Pos(1, 7), Pos(1, 2)),
    },
    Lesson {
        title: "给小马找路",
        prompt: "小马的前面被挡住了。它能从哪边跳到黑卒那里？",
        hint: "从红马往右看。先横走一格，再斜着跳。",
        success: "马腿通了，小马就能跳过去！",
        answer: Slide(Pos(2, 7), Pos(4, 6)),
    },
    Lesson {
        title: "自己来将军",
        prompt: "轮到你啦！移动红车，让它在直线上看见黑将。",
        hint: "把车开到黑将那一列，看看中间有没有棋子。",
        success: "将军！黑将必须先躲开。",
        answer: Slide(Pos(0, 2), Pos(4, 2)),
    },
];
const GO: [Lesson; COUNT] = [
    Lesson {
        title: "找一颗小星星",
        prompt: "把黑棋放在线和线交叉的正中间。",
        hint: "找到棋盘中间的小圆点，轻轻点一下。",
        success: "交叉点就是棋子的座位！",
        answer: Place(Pos(4, 4)),
    },
    Lesson {
        title: "堵住最后一口气",
        prompt: "白棋还剩一个出口。放一颗黑棋，把出口堵住吧。",
        hint: "找白棋上下左右最后一个空点。",
        success: "四个出口都堵住了，白棋被提走啦！",
        answer: Place(Pos(4, 5)),
    },
    Lesson {
        title: "手拉手救朋友",
        prompt: "这回黑棋快没气了。用一颗黑棋，把它和下面的朋友连起来。",
        hint: "把棋放在两颗黑棋中间，它们就能一起呼吸。",
        success: "连成一片的棋子可以一起用这些气！",
        answer: Place(Pos(4, 5)),
    },
    Lesson {
        title: "找两颗棋的出口",
        prompt: "这两颗白棋手拉着手。你能一步把它们一起围住吗？",
        hint: "沿着两颗白棋的外边找一圈，哪里还空着？",
        success: "两颗白棋一起离开了棋盘！",
        answer: Place(Pos(4, 5)),
    },
];
const JUNQI: [Lesson; COUNT] = [
    Lesson {
        title: "躲进小圆营",
        prompt: "点点红色排长，把它送进右下方的圆形行营。",
        hint: "沿斜线走一步，进入圆圆的行营。",
        success: "住进行营，对方就吃不到它啦！",
        answer: Slide(Pos(0, 8), Pos(1, 9)),
    },
    Lesson {
        title: "看看谁能吃谁",
        prompt: "红色师长比蓝色排长大。让师长走一步吃掉排长。",
        hint: "点师长，再点它正前方的排长。",
        success: "师长留在了排长原来的位置！",
        answer: Slide(Pos(2, 6), Pos(2, 5)),
    },
    Lesson {
        title: "工兵坐火车",
        prompt: "工兵会沿铁路拐弯！让它绕过去，搬走地雷。",
        hint: "先沿粗线向上，再向右拐到地雷。",
        success: "工兵排掉了地雷，自己还在！",
        answer: Slide(Pos(0, 4), Pos(2, 1)),
    },
    Lesson {
        title: "找到那面旗",
        prompt: "蓝方的军旗就在大本营。你能走一步取到它吗？",
        hint: "找写着军旗的蓝棋，让旁边的红工兵走过去。",
        success: "拿到了军旗，这盘棋你赢啦！",
        answer: Slide(Pos(1, 1), Pos(1, 0)),
    },
];
const CHESS: [Lesson; COUNT] = [
    Lesson {
        title: "城堡开动啦",
        prompt: "白方的车像一座小城堡。让它沿直线吃到黑兵。",
        hint: "点白车，再点它正前方的黑兵。",
        success: "车可以沿一条直线走好多格！",
        answer: Slide(Pos(0, 6), Pos(0, 2)),
    },
    Lesson {
        title: "小马跳过朋友",
        prompt: "白马前面有朋友，照样能跳！让它跳到黑兵那里。",
        hint: "小马走一个拐弯，两格再一格。",
        success: "国际象棋的小马能越过别的棋子！",
        answer: Slide(Pos(1, 7), Pos(2, 5)),
    },
    Lesson {
        title: "给国王搬家",
        prompt: "白王和车一起搬家。让白王向右走两格。",
        hint: "先点王，再点右边第二格，车会自己跟过来。",
        success: "王和车都搬好了，这叫王车易位！",
        answer: Slide(Pos(4, 7), Pos(6, 7)),
    },
    Lesson {
        title: "围住黑王",
        prompt: "白王会保护王后。把王后送到黑王旁边，让它无路可走。",
        hint: "让白后往上走一格，白王正好护着它。",
        success: "将死！两个好伙伴一起围住了黑王。",
        answer: Slide(Pos(6, 2), Pos(6, 1)),
    },
];
const HALMA: [Lesson; COUNT] = [
    Lesson {
        title: "搬到隔壁",
        prompt: "点点红珠，再点它左上方紧挨着的空窝。",
        hint: "一次走一小步，搬到发亮的空窝里。",
        success: "旁边有空窝，就能走一步！",
        answer: Slide(Pos(12, 12), Pos(11, 11)),
    },
    Lesson {
        title: "借珠子搭桥",
        prompt: "让红珠跳过紧挨着的蓝珠，落到它背后的空窝。",
        hint: "沿直线跳一颗，蓝珠会留在原地。",
        success: "跳过去啦！小桥还在，谁都能用。",
        answer: Slide(Pos(12, 12), Pos(10, 10)),
    },
    Lesson {
        title: "一口气跳两次",
        prompt: "这里有两座桥。让最下面的红珠连跳两次，到上面的空窝。",
        hint: "先往左上跳，再往右上跳。直接点最后的空窝。",
        success: "一回合能连续跳，还能换方向！",
        answer: Slide(Pos(12, 12), Pos(12, 8)),
    },
    Lesson {
        title: "送最后一颗回家",
        prompt: "顶上的新家还差一颗珠子。你能把外面的红珠送回家吗？",
        hint: "从家门外的红珠出发，借蓝珠跳进最后的空窝。",
        success: "十颗红珠到齐啦！",
        answer: Slide(Pos(9, 5), Pos(11, 3)),
    },
];
const REVERSI: [Lesson; COUNT] = [
    Lesson {
        title: "做个小夹心",
        prompt: "把白棋夹在两颗黑棋中间，看看它会变成什么颜色。",
        hint: "白棋左边有黑棋，在白棋右边放一颗。",
        success: "夹心翻过来，白棋变成黑棋啦！",
        answer: Place(Pos(4, 3)),
    },
    Lesson {
        title: "一夹就是一串",
        prompt: "两颗白棋排成一串。给它们另一头也放上黑棋。",
        hint: "从左边的黑棋看过去，点白棋串右边的空格。",
        success: "一整串白棋都翻过来了！",
        answer: Place(Pos(5, 3)),
    },
    Lesson {
        title: "斜着也能夹",
        prompt: "这回白棋斜着排。沿这条斜线把它们夹起来。",
        hint: "沿着黑、白、白往右下看，下一格就是落点。",
        success: "横着、竖着、斜着都可以夹！",
        answer: Place(Pos(5, 5)),
    },
    Lesson {
        title: "守住小角落",
        prompt: "哪个角落能翻到白棋？把黑棋放在那里，让它稳稳住下。",
        hint: "看看左上角。它和黑棋之间正好隔着白棋。",
        success: "角落里的棋永远不会被夹走！",
        answer: Place(Pos(0, 0)),
    },
];

pub(super) fn lesson(kind: GameKind, i: usize) -> (&'static Lesson, Position) {
    use Side::{First as A, Second as B};
    let (lessons, game) = match kind {
        GameKind::Xiangqi => {
            use Man::*;
            let mut g = Xiangqi::default();
            g.cells.set(Pos(4, 9), Some((A, King)));
            g.cells.set(Pos(4, 0), Some((B, King)));
            g.cells.set(Pos(4, 5), Some((A, Pawn)));
            let pieces: &[_] = match i {
                0 => &[(Pos(0, 7), A, Rook), (Pos(0, 4), B, Pawn)],
                1 => &[
                    (Pos(1, 7), A, Cannon),
                    (Pos(1, 5), A, Pawn),
                    (Pos(1, 2), B, Horse),
                ],
                2 => &[
                    (Pos(2, 7), A, Horse),
                    (Pos(2, 6), A, Pawn),
                    (Pos(4, 6), B, Pawn),
                ],
                _ => &[(Pos(0, 2), A, Rook)],
            };
            for &(p, s, m) in pieces {
                g.cells.set(p, Some((s, m)));
            }
            (&XIANGQI, Game::Xiangqi(g))
        }
        GameKind::Go => {
            let g = match i {
                0 => Go::new(GoSize::Nine),
                1 => Go::layout(
                    GoSize::Nine,
                    &[Pos(3, 4), Pos(5, 4), Pos(4, 3)],
                    &[Pos(4, 4)],
                ),
                2 => Go::layout(
                    GoSize::Nine,
                    &[Pos(4, 4), Pos(4, 6)],
                    &[Pos(3, 4), Pos(5, 4), Pos(4, 3)],
                ),
                _ => Go::layout(
                    GoSize::Nine,
                    &[Pos(3, 4), Pos(4, 3), Pos(5, 3), Pos(6, 4), Pos(5, 5)],
                    &[Pos(4, 4), Pos(5, 4)],
                ),
            };
            (&GO, Game::Go(Box::new(g)))
        }
        GameKind::Junqi => {
            use Rank::*;
            let mut g = Junqi::default();
            g.cells.set(Pos(3, 11), Some((A, Flag)));
            g.cells.set(Pos(1, 0), Some((B, Flag)));
            let pieces: &[_] = match i {
                0 => &[(Pos(0, 8), A, Platoon)],
                1 => &[(Pos(2, 6), A, Division), (Pos(2, 5), B, Platoon)],
                2 => &[(Pos(0, 4), A, Engineer), (Pos(2, 1), B, Mine)],
                _ => &[(Pos(1, 1), A, Engineer), (Pos(0, 1), B, Marshal)],
            };
            for &(p, s, r) in pieces {
                g.cells.set(p, Some((s, r)));
            }
            (&JUNQI, Game::Junqi(g))
        }
        GameKind::Chess => {
            let fen = [
                "4k3/8/p7/8/8/8/R7/4K3 w - - 0 1",
                "4k3/8/8/8/8/2p5/1P6/1N2K3 w - - 0 1",
                "4k3/8/8/8/8/8/8/4K2R w K - 0 1",
                "7k/8/5KQ1/8/8/8/8/8 w - - 0 1",
            ][i];
            (&CHESS, Game::Chess(Chess::fen(fen)))
        }
        GameKind::ChineseCheckers => {
            let mut g = Halma::default();
            if i == 3 {
                for p in points(25, 4).filter(|&p| Halma::valid(p) && p != Pos(11, 3)) {
                    g.cells.set(p, Some(A));
                }
                g.cells.set(Pos(9, 5), Some(A));
                g.cells.set(Pos(10, 4), Some(B));
            } else {
                g.cells.set(Pos(12, 12), Some(A));
                if i >= 1 {
                    g.cells.set(Pos(11, 11), Some(B));
                }
                if i == 2 {
                    g.cells.set(Pos(11, 9), Some(B));
                }
            }
            (&HALMA, Game::Halma(Box::new(g)))
        }
        GameKind::Reversi => {
            let mut g = Reversi::default();
            let pieces: &[_] = match i {
                0 => &[(Pos(2, 3), A), (Pos(3, 3), B)],
                1 => &[(Pos(2, 3), A), (Pos(3, 3), B), (Pos(4, 3), B)],
                2 => &[(Pos(2, 2), A), (Pos(3, 3), B), (Pos(4, 4), B)],
                _ => &[
                    (Pos(2, 0), A),
                    (Pos(1, 0), B),
                    (Pos(2, 3), A),
                    (Pos(3, 3), B),
                ],
            };
            for &(p, s) in pieces {
                g.cells.set(p, Some(s));
            }
            (&REVERSI, Game::Reversi(g))
        }
        _ => unreachable!("只有棋类游戏提供棋类小课"),
    };
    (&lessons[i], Position::from_game(game))
}
impl Lesson {
    pub fn solves(&self, kind: GameKind, number: usize, mv: Play) -> bool {
        self.answer == mv
            || (kind == GameKind::Xiangqi && number == 3 && mv == Slide(Pos(0, 2), Pos(0, 0)))
    }
}
