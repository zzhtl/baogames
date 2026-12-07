use super::*;
use crate::game::model::GameKind::*;
use rand::{SeedableRng, rngs::StdRng};
use rules::Side::{First as A, Second as B};

#[test]
fn openings_and_hit_targets_match_each_board() {
    let initial = |kind| Position::new(kind, GoSize::Nineteen).legal().len();
    assert_eq!(initial(Xiangqi), 44);
    assert_eq!(initial(Chess), 20);
    assert_eq!(initial(Go), 362);
    assert_eq!(Position::new(Go, GoSize::Nine).legal().len(), 82);
    assert_eq!(go::stars(GoSize::Nineteen).len(), 9);
    assert!(go::stars(GoSize::Nineteen).contains(&Pos(9, 9)));
    assert_eq!(initial(Reversi), 4);
    for &kind in GameKind::BOARD {
        let p = Position::new(kind, GoSize::Nineteen);
        let (w, h) = p.dimensions();
        for q in points(w, h).filter(|&q| p.valid(q)) {
            assert_eq!(view::cell_at(&p, view::center(&p, q)), Some(q));
        }
        assert_eq!(view::cell_at(&p, Vec2::new(200.0, -60.0)), None);
    }
}

#[test]
fn xiangqi_blocked_horse_elephant_and_facing_kings() {
    use xiangqi::Man::*;
    let mut g = xiangqi::Xiangqi::default();
    for (p, s, m) in [
        (Pos(4, 9), A, King),
        (Pos(4, 0), B, King),
        (Pos(4, 5), A, Rook),
        (Pos(1, 9), A, Horse),
        (Pos(1, 8), A, Pawn),
        (Pos(2, 9), A, Elephant),
        (Pos(3, 8), A, Pawn),
    ] {
        g.cells.set(p, Some((s, m)));
    }
    let moves = g.legal(A);
    assert!(!moves.contains(&Play::Slide(Pos(4, 5), Pos(5, 5))));
    assert!(!moves.contains(&Play::Slide(Pos(1, 9), Pos(2, 7))));
    assert!(!moves.contains(&Play::Slide(Pos(2, 9), Pos(4, 7))));
    assert!(!moves.contains(&Play::Slide(Pos(2, 9), Pos(0, 7))));
    g.cells.set(Pos(1, 8), None);
    assert!(g.legal(A).contains(&Play::Slide(Pos(2, 9), Pos(0, 7))));
    assert!(g.legal(A).contains(&Play::Slide(Pos(1, 9), Pos(2, 7))));
    g.cells.set(Pos(4, 5), None);
    assert!(g.in_check(A));
}

#[test]
fn go_forbids_suicide_and_ko_and_scores_two_passes() {
    use Play::*;
    let p = Pos(3, 3);
    let mut g = go::Go::layout(
        GoSize::Nine,
        &[Pos(2, 3), Pos(4, 3), Pos(3, 2)],
        &[p, Pos(2, 4), Pos(4, 4), Pos(3, 5)],
    );
    g.play(A, Place(Pos(3, 4)));
    assert_eq!(g.at(p), None);
    assert!(!g.legal(B).contains(&Place(p)));
    g.play(B, Place(Pos(8, 8)));
    g.play(A, Place(Pos(0, 0)));
    assert!(g.legal(B).contains(&Place(p)));
    let g = go::Go::layout(
        GoSize::Nine,
        &[],
        &[Pos(2, 3), Pos(4, 3), Pos(3, 2), Pos(3, 4)],
    );
    assert!(!g.legal(A).contains(&Place(p)));
    let mut p = Position::new(Go, GoSize::Nineteen);
    p.play(Pass);
    assert_eq!(p.outcome(&p.legal()), None);
    p.play(Pass);
    assert_eq!(p.outcome(&p.legal()), None);
    let Game::Go(g) = &mut p.game else {
        unreachable!()
    };
    assert_eq!(g.reviewer(), Some(A));
    g.confirm(true);
    assert_eq!(g.reviewer(), Some(B));
    g.confirm(true);
    assert_eq!(p.outcome(&p.legal()), Some(Outcome::Win(B)));
    let g = go::Go::layout(GoSize::Nine, &[Pos(0, 1), Pos(1, 0)], &[Pos(8, 8)]);
    let count = g.count();
    assert_eq!(count.before_komi(A) - count.before_komi(B), 2.0);
    assert_eq!(count.lead_quarters(), -11);
}

#[test]
fn junqi_has_twenty_five_pieces_protected_camps_and_special_combat() {
    use junqi::Rank::*;
    let g = junqi::Junqi::new();
    for side in [A, B] {
        assert_eq!(g.cells.occupied().filter(|(_, v)| v.0 == side).count(), 25);
        for (p, (_, r)) in g.cells.occupied().filter(|(_, v)| v.0 == side) {
            assert!(!junqi::camp(p));
            if r == Flag {
                assert!(junqi::base(p));
            }
            if matches!(r, Flag | Mine) || junqi::base(p) {
                assert!(!g.legal(side).iter().any(|m| m.from() == Some(p)));
            }
        }
    }
    let mut g = junqi::Junqi::default();
    g.cells.set(Pos(0, 4), Some((A, Engineer)));
    g.cells.set(Pos(2, 1), Some((B, Mine)));
    g.cells.set(Pos(1, 4), Some((B, Platoon)));
    let jump = Play::Slide(Pos(0, 4), Pos(2, 1));
    assert!(g.legal(A).contains(&jump));
    assert!(!g.legal(A).contains(&Play::Slide(Pos(0, 4), Pos(1, 4))));
    let mut normal = g.clone();
    normal.cells.set(Pos(0, 4), Some((A, Marshal)));
    assert!(!normal.legal(A).contains(&jump));
    g.play(jump);
    assert_eq!(g.cells.get(Pos(2, 1)), Some((A, Engineer)));
    for (r, defender, expected) in [
        (Bomb, Marshal, None),
        (Marshal, Mine, Some((B, Mine))),
        (Division, Division, None),
        (Platoon, Flag, Some((A, Platoon))),
    ] {
        let mut g = junqi::Junqi::default();
        g.cells.set(Pos(0, 2), Some((A, r)));
        g.cells.set(Pos(0, 1), Some((B, defender)));
        g.play(Play::Slide(Pos(0, 2), Pos(0, 1)));
        assert_eq!(g.cells.get(Pos(0, 1)), expected);
    }
}

#[test]
fn chess_castling_en_passant_underpromotion_and_draw() {
    let mut g = chess::Chess::fen("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    let castle = Play::Slide(Pos(4, 7), Pos(6, 7));
    assert!(g.legal().contains(&castle));
    g.play(castle);
    assert_eq!(g.piece(Pos(5, 7)), Some((A, "车")));
    assert_eq!(g.piece(Pos(6, 7)), Some((A, "王")));
    let mut g = chess::Chess::fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1");
    let ep = Play::Slide(Pos(4, 3), Pos(3, 2));
    assert!(g.legal().contains(&ep));
    g.play(ep);
    assert!(g.piece(Pos(3, 3)).is_none());
    let g = chess::Chess::fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    assert_eq!(
        g.legal()
            .iter()
            .filter(|m| matches!(m, Play::Promote(..)))
            .count(),
        4
    );
    let mut stage = BoardStage::new(Chess, BoardMode::Local, Difficulty::Easy, GoSize::Nineteen);
    stage.pos = Position::from_game(Game::Chess(g));
    stage.moves = stage.pos.legal();
    stage.pick(Pos(0, 1));
    stage.pick(Pos(0, 0));
    assert!(stage.promotion.is_some());
    assert_eq!(stage.ply, 0);
    stage.play(Play::Promote(Pos(0, 1), Pos(0, 0), Piece::Knight));
    assert_eq!(stage.pos.piece(Pos(0, 0)), Some((A, "马")));
    assert_eq!(stage.result, Some(Outcome::Draw));
    let g = chess::Chess::fen("7k/5K2/6Q1/8/8/8/8/8 b - - 0 1");
    assert_eq!(g.outcome(B, g.legal().is_empty()), Some(Outcome::Draw));
}

#[test]
fn halma_star_and_multihops_preserve_every_bridge() {
    let mut g = halma::Halma::new();
    assert_eq!(
        points(25, 17).filter(|&p| halma::Halma::valid(p)).count(),
        121
    );
    assert_eq!(g.cells.occupied().count(), 20);
    g = halma::Halma::default();
    let (start, bridge, mid, bridge2, end) = (
        Pos(12, 12),
        Pos(11, 11),
        Pos(10, 10),
        Pos(11, 9),
        Pos(12, 8),
    );
    g.cells.set(start, Some(A));
    g.cells.set(bridge, Some(A));
    g.cells.set(bridge2, Some(B));
    let moves = g.legal(A);
    assert!(moves.contains(&Play::Slide(start, mid)));
    assert!(moves.contains(&Play::Slide(start, end)));
    assert!(!moves.contains(&Play::Slide(start, start)));
    g.cells.slide(start, end);
    assert_eq!(
        (g.cells.get(bridge), g.cells.get(bridge2)),
        (Some(A), Some(B))
    );
}

#[test]
fn reversi_forced_pass_and_end_count() {
    let mut g = reversi::Reversi::default();
    for p in points(8, 8) {
        g.cells.set(p, Some(A));
    }
    g.cells.set(Pos(0, 0), None);
    g.cells.set(Pos(2, 0), Some(B));
    let mut p = Position::from_game(Game::Reversi(g));
    assert_eq!(p.legal(), [Play::Pass]);
    p.play(Play::Pass);
    assert_eq!(p.legal(), [Play::Place(Pos(0, 0))]);
    p.play(Play::Place(Pos(0, 0)));
    assert_eq!(p.outcome(&p.legal()), Some(Outcome::Win(A)));
    assert_eq!(p.piece(Pos(1, 0)), Some((B, "")));
}

#[test]
fn every_lesson_retries_without_spending_a_turn_then_accepts_real_input() {
    for &kind in GameKind::BOARD {
        let mut s = BoardStage::new(kind, BoardMode::Learn, Difficulty::Expert, GoSize::Nineteen);
        for i in 0..lesson::COUNT {
            s.load_lesson(i);
            let answer = s.lesson.as_ref().unwrap().card.answer;
            assert!(s.moves.contains(&answer), "{kind:?} {i}: {answer:?}");
            assert_eq!(s.guided_point().is_none(), i + 1 == lesson::COUNT);
            let before = s.moves.clone();
            s.play(Play::Pass);
            assert_eq!(s.ply, 0);
            assert_eq!(s.pos.turn, A);
            assert_eq!(s.moves, before);
            assert!(!s.lesson.as_ref().unwrap().solved);
            assert!(s.guided_point().is_some());
            if let Some(a) = answer.from() {
                s.pick(a);
                assert_eq!(s.guided_point(), answer.to());
            }
            s.pick(answer.to().unwrap());
            assert!(s.lesson.as_ref().unwrap().solved, "{kind:?} {i}");
            assert_eq!(s.ply, 1);
            if i == 3 {
                match &s.pos.game {
                    Game::Chess(_) | Game::Junqi(_) | Game::Halma(_) => {
                        assert_eq!(s.pos.outcome(&s.moves), Some(Outcome::Win(A)))
                    }
                    Game::Xiangqi(_) => assert!(s.pos.in_check()),
                    Game::Go(g) => assert!(g.at(Pos(4, 4)).is_none() && g.at(Pos(5, 4)).is_none()),
                    Game::Reversi(g) => assert_eq!(g.cells.get(Pos(0, 0)), Some(A)),
                }
            }
        }
    }
}

#[test]
fn four_computers_reply_legally_in_every_game() {
    let mut rng = StdRng::seed_from_u64(12);
    for &kind in GameKind::BOARD {
        let mut pos = Position::new(kind, GoSize::Nineteen);
        let opening = pos.legal()[0];
        pos.play(opening);
        for level in Difficulty::ALL {
            let m = ai::choose(&pos, level, &mut rng).unwrap();
            assert!(pos.legal().contains(&m), "{kind:?} {level:?}");
        }
    }
}

#[test]
fn stronger_computers_spot_mate_and_pass_for_a_go_win() {
    let mut rng = StdRng::seed_from_u64(341);
    for d in [Difficulty::Medium, Difficulty::Hard, Difficulty::Expert] {
        let (_, mut p) = lesson::lesson(Chess, 3);
        let m = ai::choose(&p, d, &mut rng).unwrap();
        p.play(m);
        assert_eq!(p.outcome(&p.legal()), Some(Outcome::Win(A)), "{d:?} {m:?}");
    }
    let mut p = Position::new(Go, GoSize::Nineteen);
    p.play(Play::Pass);
    for d in Difficulty::ALL {
        assert_eq!(ai::choose(&p, d, &mut rng), Some(Play::Pass));
    }
}

#[test]
fn a_full_reversi_game_finishes_with_the_visible_board_counts() {
    let mut rng = StdRng::seed_from_u64(451);
    let mut p = Position::new(Reversi, GoSize::Nineteen);
    for _ in 0..125 {
        let legal = p.legal();
        if let Some(outcome) = p.outcome(&legal) {
            let Game::Reversi(g) = &p.game else {
                unreachable!()
            };
            assert_eq!(outcome, g.result());
            return;
        }
        let level = if p.turn == A {
            Difficulty::Medium
        } else {
            Difficulty::Hard
        };
        let m = ai::choose(&p, level, &mut rng).unwrap();
        p.play(m);
    }
    panic!("黑白棋应在有限手数内结算");
}

#[test]
fn deeper_search_sees_the_reply_to_a_poisoned_capture() {
    // 黑车看似白送，吃车后 e6 的黑兵可以立即吃掉白后。
    let p = Position::from_game(Game::Chess(chess::Chess::fen(
        "6k1/8/4p3/3r4/8/8/8/3Q2K1 w - - 0 1",
    )));
    let capture = Play::Slide(Pos(3, 7), Pos(3, 3));
    let mut rng = StdRng::seed_from_u64(7);
    assert_eq!(ai::choose(&p, Difficulty::Medium, &mut rng), Some(capture));
    for level in [Difficulty::Hard, Difficulty::Expert] {
        assert_ne!(ai::choose(&p, level, &mut rng), Some(capture));
    }
}

#[test]
fn go_last_row_corner_capture_and_ko_work_on_the_standard_board() {
    let mut g = go::Go::layout(GoSize::Nineteen, &[Pos(17, 18)], &[Pos(18, 18), Pos(0, 18)]);
    assert!(g.legal(A).contains(&Play::Place(Pos(18, 17))));
    g.play(A, Play::Place(Pos(18, 17)));
    assert_eq!(g.at(Pos(18, 18)), None);
    assert_eq!(g.at(Pos(0, 18)), Some(B));
    assert_eq!(g.captures, [1, 0]);

    let recapture = Pos(16, 16);
    let mut ko = go::Go::layout(
        GoSize::Nineteen,
        &[Pos(15, 16), Pos(17, 16), Pos(16, 15)],
        &[recapture, Pos(15, 17), Pos(17, 17), Pos(16, 18)],
    );
    ko.play(A, Play::Place(Pos(16, 17)));
    assert!(!ko.legal(B).contains(&Play::Place(recapture)));
    ko.play(B, Play::Pass);
    ko.play(A, Play::Pass);
    ko.resume();
    assert!(
        !ko.legal(B).contains(&Play::Place(recapture)),
        "续弈仍须遵守同形规则"
    );
    ko.play(B, Play::Place(Pos(1, 1)));
    ko.play(A, Play::Place(Pos(2, 2)));
    assert!(ko.legal(B).contains(&Play::Place(recapture)));
}

#[test]
fn go_marks_connected_dead_stones_and_counts_shared_space_and_komi() {
    let mut g = go::Go::layout(
        GoSize::Nineteen,
        &[Pos(0, 2), Pos(1, 2), Pos(2, 2), Pos(2, 1), Pos(2, 0)],
        &[Pos(0, 0), Pos(1, 0), Pos(18, 18)],
    );
    g.play(A, Play::Pass);
    g.play(B, Play::Pass);
    assert!(g.legal(A).is_empty());
    g.toggle_group(Pos(0, 0));
    assert!(g.marked(Pos(1, 0)) && !g.marked(Pos(18, 18)));
    let count = g.count();
    assert_eq!(count.owner(Pos(0, 0)), Some(A));
    assert_eq!(count.owner(Pos(9, 9)), None);
    assert_eq!(count.before_komi(A), 184.5);
    assert_eq!(count.before_komi(B), 176.5);
    assert_eq!(count.lead_quarters(), 1);
    g.confirm(true);
    assert_eq!(g.reviewer(), Some(B));
    g.toggle_group(Pos(1, 0));
    g.confirm(true);
    assert_eq!(g.reviewer(), Some(A), "对手改了标记，原先的确认须作废");
    g.resume();
    assert!(!g.marked(Pos(0, 0)) && !g.finished());
    assert_eq!(g.at(Pos(1, 0)), Some(B));
    assert!(g.legal(A).contains(&Play::Place(Pos(18, 17))));
    g.play(A, Play::Pass);
    g.play(B, Play::Pass);
    g.toggle_group(Pos(1, 0));
    g.confirm(true);
    g.confirm(true);
    assert!(g.finished());
    assert_eq!(g.count().winner(), Outcome::Win(A));
}

#[test]
fn go_lessons_stay_small_and_both_free_play_sizes_reach_scoring() {
    let mut teaching = BoardStage::new(Go, BoardMode::Learn, Difficulty::Easy, GoSize::Nineteen);
    for n in 0..lesson::COUNT {
        teaching.load_lesson(n);
        assert_eq!(teaching.pos.dimensions(), (9, 9));
    }
    for size in [GoSize::Nine, GoSize::Nineteen] {
        let mut stage = BoardStage::new(Go, BoardMode::Computer, Difficulty::Hard, size);
        let n = size.lines();
        assert_eq!(stage.pos.dimensions(), (n, n));
        stage.play(Play::Place(Pos(n - 1, n - 1)));
        stage.play(Play::Pass);
        stage.play(Play::Pass);
        assert!(!stage.auto_turn() && stage.result.is_none());
        stage.resume_go();
        assert_eq!(stage.pos.piece(Pos(n - 1, n - 1)), Some((A, "")));
        assert_eq!(stage.pos.turn, B);
        stage.play(Play::Pass);
        stage.play(Play::Pass);
        stage.confirm_go();
        assert!(stage.result.is_some());
    }
}

#[test]
fn standard_go_computer_reads_a_midgame_with_stones_in_all_quadrants() {
    let mut rng = StdRng::seed_from_u64(313);
    use rand::seq::SliceRandom;
    let mut p = Position::new(Go, GoSize::Nineteen);
    for _ in 0..100 {
        let mut moves = p.legal();
        moves.retain(|m| *m != Play::Pass);
        p.play(*moves.choose(&mut rng).unwrap());
    }
    let legal = p.legal();
    for level in Difficulty::ALL {
        let reply = ai::choose(&p, level, &mut rng).unwrap();
        assert!(legal.contains(&reply));
    }
}

#[test]
fn a_complete_19_line_game_reaches_agreed_area_scoring() {
    let mut rng = StdRng::seed_from_u64(705);
    let mut pos = Position::new(Go, GoSize::Nineteen);
    for ply in 0..1600 {
        let Game::Go(g) = &mut pos.game else {
            unreachable!()
        };
        if g.reviewer().is_some() {
            assert!(ply > 100);
            g.confirm(true);
            g.confirm(true);
            let count = g.count();
            assert_eq!(count.before_komi(A) + count.before_komi(B), 361.0);
            assert_eq!(pos.outcome(&pos.legal()), Some(count.winner()));
            return;
        }
        let next = ai::choose(&pos, Difficulty::Easy, &mut rng).unwrap();
        pos.play(next);
    }
    panic!("固定种子的十九路对局应正常收完");
}

#[test]
fn computer_disputes_live_white_stones_but_accepts_a_forced_capture() {
    let mut stage = BoardStage::new(
        Go,
        BoardMode::Computer,
        Difficulty::Expert,
        GoSize::Nineteen,
    );
    let p = Pos(0, 0);
    stage.pos = Position::from_game(Game::Go(Box::new(go::Go::layout(
        GoSize::Nineteen,
        &[Pos(0, 1), Pos(1, 1), Pos(2, 0)],
        &[p, Pos(15, 15)],
    ))));
    stage.moves = stage.pos.legal();
    stage.play(Play::Pass);
    stage.play(Play::Pass);
    stage.pick(Pos(15, 15));
    stage.confirm_go();
    assert!(stage.result.is_none() && stage.go_reviewer().is_some());
    assert_eq!(stage.cursor, Pos(15, 15));
    stage.pick(Pos(15, 15));
    stage.pick(p);
    stage.confirm_go();
    assert!(stage.result.is_some());
}
