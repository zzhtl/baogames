use super::constants::{LEVEL_TIME, LEVELS};
use super::resources::{SokobanStage, Tile};
use super::setup::parse_level;
use super::resources::MoveSnapshot;
use super::systems::{box_in_dead_corner, try_move, undo_last};
use bevy::prelude::*;

fn make_stage(lines: &[&str]) -> SokobanStage {
    let (cols, rows, tiles, boxes, player) = parse_level(lines);
    SokobanStage {
        cols,
        rows,
        cell_size: 1.0,
        origin: Vec2::ZERO,
        tiles,
        initial_boxes: boxes.clone(),
        initial_player: player,
        initial_time: 60.0,
        boxes,
        player,
        moves: 0,
        pushes: 0,
        time_left: 60.0,
        move_cd: 0.0,
        message: String::new(),
        message_clock: 0.0,
        history: Vec::new(),
    }
}

#[test]
fn level_count_matches_time() {
    assert_eq!(LEVELS.len(), LEVEL_TIME.len());
}

#[test]
fn levels_have_matching_boxes_and_goals() {
    for (i, lvl) in LEVELS.iter().enumerate() {
        let (_, _, tiles, boxes, _) = parse_level(lvl);
        let goals = tiles.iter().filter(|t| **t == Tile::Goal).count();
        assert!(
            !boxes.is_empty(),
            "level {} has no boxes",
            i + 1
        );
        assert_eq!(
            boxes.len(),
            goals,
            "level {} boxes ({}) != goals ({})",
            i + 1,
            boxes.len(),
            goals
        );
    }
}

#[test]
fn levels_have_exactly_one_player() {
    for (i, lvl) in LEVELS.iter().enumerate() {
        let count: usize = lvl
            .iter()
            .map(|s| s.chars().filter(|c| *c == '@' || *c == '+').count())
            .sum();
        assert_eq!(count, 1, "level {} player markers = {}", i + 1, count);
    }
}

#[test]
fn cannot_walk_into_wall() {
    let lines = [
        "###",
        "#@#",
        "###",
    ];
    let mut s = make_stage(&lines);
    assert!(!try_move(&mut s, (1, 0)));
    assert!(!try_move(&mut s, (-1, 0)));
    assert!(!try_move(&mut s, (0, 1)));
    assert!(!try_move(&mut s, (0, -1)));
    assert_eq!(s.moves, 0);
}

#[test]
fn push_box_onto_goal_completes() {
    let lines = [
        "#####",
        "#   #",
        "#@$.#",
        "#   #",
        "#####",
    ];
    let mut s = make_stage(&lines);
    assert!(try_move(&mut s, (1, 0))); // 推箱子向右一格
    assert_eq!(s.pushes, 1);
    assert!(s.all_boxes_done(), "box should be on goal");
}

#[test]
fn cannot_push_two_boxes_in_a_row() {
    let lines = [
        "######",
        "#@$$.#",
        "######",
    ];
    let mut s = make_stage(&lines);
    assert!(!try_move(&mut s, (1, 0)));
    assert_eq!(s.pushes, 0);
    assert_eq!(s.moves, 0);
}

#[test]
fn cannot_push_box_into_wall() {
    let lines = [
        "####",
        "#@$#",
        "####",
    ];
    let mut s = make_stage(&lines);
    assert!(!try_move(&mut s, (1, 0)));
    assert_eq!(s.pushes, 0);
}

#[test]
fn undo_restores_player_box_and_counters() {
    let lines = ["#####", "#@$.#", "#####"];
    let mut stage = make_stage(&lines);
    stage.history.push(MoveSnapshot {
        boxes: stage.boxes.clone(),
        player: stage.player,
        moves: stage.moves,
        pushes: stage.pushes,
    });
    assert!(try_move(&mut stage, (1, 0)));
    assert!(stage.all_boxes_done());
    assert!(undo_last(&mut stage));
    assert_eq!(stage.player, (1, 1));
    assert_eq!(stage.boxes, vec![(2, 1)]);
    assert_eq!(stage.moves, 0);
    assert_eq!(stage.pushes, 0);
}

#[test]
fn non_goal_wall_corner_is_reported_as_dead() {
    let lines = ["#####", "# $@#", "#  .#", "#####"];
    let stage = make_stage(&lines);
    assert!(box_in_dead_corner(&stage, (1, 1)));
    assert!(!box_in_dead_corner(&stage, (3, 2)), "目标格不是死角");
}

#[test]
fn every_level_has_a_playable_solution() {
    let solutions = [
        "rrr",
        "uu",
        "rrrrlllddldrrr",
        "lurrdruuurul",
        "luudrrdruulull",
        "dluuuulurrrddldluudrruull",
        "lluurrllddrrruuudlllluurdduuurrdr",
        "lluulurdrrluldddrrrruuurullrdddluu",
        "drruulllrurdruulullldddrruldlduuu",
        "ruurruurullrddllddlluulurdrudrrdruu",
    ];
    for (index, lines) in LEVELS.iter().enumerate() {
        let mut stage = make_stage(lines);
        for ch in solutions[index].chars() {
            let dir = match ch {
                'u' => (0, -1),
                'd' => (0, 1),
                'l' => (-1, 0),
                'r' => (1, 0),
                _ => unreachable!(),
            };
            assert!(try_move(&mut stage, dir), "第 {} 关发生阻挡", index + 1);
        }
        assert!(stage.all_boxes_done(), "第 {} 关未完成", index + 1);
    }
}
