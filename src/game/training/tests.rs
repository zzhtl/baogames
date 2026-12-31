use super::logic::*;
use super::*;
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn all_training_games_generate_valid_boards_for_both_ages_and_every_level() {
    assert_eq!(GameKind::TRAINING, &GameKind::PUZZLE[8..]);
    let mut rng = StdRng::seed_from_u64(2741);
    for &kind in GameKind::TRAINING {
        for age in [AgeTier::Junior, AgeTier::Senior] {
            for level in 1..=10 {
                for _ in 0..12 {
                    let game = Challenge::new(kind, level, age, &mut rng);
                    let (cols, rows) = game.dimensions();
                    let cursor = game.initial_cursor();
                    assert!(cursor < cols * rows);
                    assert!(cols > 0 && rows > 0);
                    match game {
                        Challenge::Pattern(g) => {
                            assert_eq!(g.options.iter().filter(|&&v| v == g.answer).count(), 1);
                            let mut unique = g.options.clone();
                            unique.sort();
                            unique.dedup();
                            assert_eq!(unique.len(), 4);
                            assert!(g.sequence.len() >= 5);
                        }
                        Challenge::Flash(g) => {
                            assert!(g.target.iter().any(|&on| on));
                            assert!(g.target.iter().any(|&on| !on));
                            assert!(g.preview >= 2.0);
                        }
                        Challenge::Mirror(g) => assert_ne!(g.source, reflect(&g.source, g.n)),
                        Challenge::Reaction(g) => assert!(g.remaining >= 1.0),
                        Challenge::Balance(g) => {
                            assert!(
                                (1..1usize << g.weights.len()).any(|mask| {
                                    g.weights
                                        .iter()
                                        .enumerate()
                                        .filter_map(|(i, &w)| {
                                            (mask & (1 << i) != 0).then_some(w as u16)
                                        })
                                        .sum::<u16>()
                                        == g.target
                                }),
                                "every balance target must be attainable"
                            );
                        }
                        Challenge::Hanoi(g) => assert!((2..=5).contains(&g.disks)),
                        Challenge::Lights(g) => assert!(g.on.iter().any(|&on| on)),
                        Challenge::Coding(g) => {
                            assert!(!g.blocked[0] && !g.blocked[g.n * g.n - 1]);
                            let path = find_route(&g.blocked, g.n).unwrap();
                            assert!(path.len() <= g.n * 2 + 4);
                            if level >= 3 {
                                let turns = path.windows(2).filter(|p| p[0] != p[1]).count();
                                assert!(turns >= 2, "第 {level} 关还能贴边直走");
                            }
                            if level >= 8 {
                                assert!(path.len() > 2 * (g.n - 1), "后期需要绕行");
                            }
                        }
                        Challenge::Rotation(g) => {
                            assert_ne!(g.target, g.current);
                            let mut rotated = g.current.clone();
                            assert!((0..3).any(|_| {
                                rotated = rotate(&rotated, g.n);
                                rotated == g.target
                            }));
                        }
                        Challenge::Detective(g) => {
                            let targets = g.items.iter().filter(|&&i| i == g.target).count();
                            assert!(targets >= 3 && targets < g.items.len());
                        }
                        Challenge::StarTrail(g) => {
                            assert_eq!(g.path.len(), 1);
                            assert!(g.open[g.path[0]]);
                            assert_eq!(g.open.iter().filter(|&&v| v).count(), g.total);
                        }
                        Challenge::Pipes(g) => {
                            assert_eq!(cursor, g.start);
                            assert!(!g.flow().1);
                            assert_eq!(g.start % cols, 0);
                            assert_eq!(g.end % cols, cols - 1);
                        }
                        Challenge::Shells(g) => {
                            assert!(g.watching());
                            assert!(g.swaps.len() >= 2);
                            assert!(g.swaps.iter().all(|&(a, b)| a < b && b < cols));
                        }
                        Challenge::FishFocus(g) => {
                            assert!(g.choices.contains(&g.fish[g.focus]));
                            assert!(g.fish.iter().any(|&d| d != g.fish[g.focus]));
                        }
                        Challenge::FruitSort(g) => {
                            assert!(!g.baskets[cursor].is_empty());
                            assert!(!g.sorted());
                            assert!(g.baskets.iter().any(Vec::is_empty));
                            assert!(g.baskets.iter().all(|b| b.len() <= g.capacity));
                        }
                        Challenge::Blocks(g) => {
                            assert_eq!(g.model.len(), cols * rows);
                            assert!(!g.solved() && (2..=4).contains(&g.limit()));
                            assert_eq!(g.views, age == AgeTier::Senior && level >= 3);
                        }
                        Challenge::Shadows(g) => {
                            let mut options = g.tokens.clone();
                            options.sort();
                            options.dedup();
                            assert_eq!(options.len(), cols * rows);
                            assert!(g.targets.len() < options.len());
                            assert!(g.targets.iter().all(|&i| i < options.len()));
                        }
                    }
                }
            }
        }
    }
}

fn find_route(board: &[bool], n: usize) -> Option<Vec<Direction>> {
    let mut queue = std::collections::VecDeque::from([0]);
    let mut previous = vec![None; n * n];
    let mut seen = vec![false; n * n];
    seen[0] = true;
    while let Some(at) = queue.pop_front() {
        if at == n * n - 1 {
            let mut path = vec![];
            let mut end = at;
            while let Some((from, dir)) = previous[end] {
                path.push(dir);
                end = from;
            }
            path.reverse();
            return Some(path);
        }
        for dir in Direction::ALL {
            let (dx, dy) = dir.delta();
            let (x, y) = ((at % n) as i32 + dx, (at / n) as i32 + dy);
            if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 {
                continue;
            }
            let next = y as usize * n + x as usize;
            if !board[next] && !seen[next] {
                seen[next] = true;
                previous[next] = Some((at, dir));
                queue.push_back(next);
            }
        }
    }
    None
}

#[test]
fn lights_scramble_can_always_be_reversed() {
    let mut rng = StdRng::seed_from_u64(19);
    for n in [3, 4] {
        for steps in 1..=7 {
            for _ in 0..40 {
                let (mut board, moves) = lights_board(&mut rng, n, steps);
                for at in moves {
                    toggle_cross(&mut board, n, at);
                }
                assert!(board.iter().all(|&on| !on));
            }
        }
    }
}

#[test]
fn mirror_and_rotation_require_the_transformed_picture() {
    let source = vec![true, true, false, false, false, false, false, false, true];
    assert_eq!(
        reflect(&source, 3),
        vec![false, true, true, false, false, false, true, false, false]
    );
    let mut copy = source.clone();
    for _ in 0..4 {
        copy = rotate(&copy, 3);
    }
    assert_eq!(copy, source);
    let mut game = Challenge::Mirror(Mirror {
        n: 3,
        source: source.clone(),
        marked: source.clone(),
    });
    assert!(matches!(
        game.act(Action::Secondary, &mut 0),
        Outcome::Mistake(_)
    ));
    if let Challenge::Mirror(g) = &mut game {
        g.marked = reflect(&source, 3);
    }
    assert_eq!(game.act(Action::Secondary, &mut 0), Outcome::Solved);
}

#[test]
fn flash_grid_hides_before_it_accepts_input() {
    let mut game = Challenge::Flash(GridRecall {
        n: 2,
        target: vec![true, false, false, true],
        marked: vec![false; 4],
        preview: 2.0,
    });
    assert_eq!(game.act(Action::Pick(0), &mut 0), Outcome::Quiet);
    game.tick(2.1);
    game.act(Action::Pick(0), &mut 0);
    assert!(matches!(
        game.act(Action::Secondary, &mut 0),
        Outcome::Mistake(_)
    ));
    game.act(Action::Pick(3), &mut 0);
    assert_eq!(game.act(Action::Secondary, &mut 0), Outcome::Solved);
}

#[test]
fn reaction_rewards_waiting_and_rejects_distractors() {
    for green in [false, true] {
        for round_shape in [false, true] {
            for shape_rule in [false, true] {
                let stimulus = Reaction {
                    green,
                    round_shape,
                    shape_rule,
                    remaining: 1.0,
                };
                let should_press = stimulus.should_press();
                let mut press = Challenge::Reaction(stimulus.clone());
                let mut wait = Challenge::Reaction(stimulus);
                assert_eq!(
                    press.act(Action::Primary, &mut 0) == Outcome::Solved,
                    should_press
                );
                assert_eq!(wait.tick(1.1) == Outcome::Solved, !should_press);
            }
        }
    }
}

#[test]
fn hanoi_validates_disk_sizes_and_undoes_moves() {
    let mut game = Hanoi::new(3);
    game.pick(0);
    game.pick(2);
    assert_eq!(game.towers[2], vec![1]);
    game.pick(0);
    assert!(matches!(game.pick(2), Outcome::Mistake(_)));
    assert_eq!(game.towers[0], vec![3, 2]);
    game.undo();
    assert_eq!(game.towers[0], vec![3, 2, 1]);
    fn solve(game: &mut Hanoi, n: usize, from: usize, to: usize, spare: usize) {
        if n == 0 {
            return;
        }
        solve(game, n - 1, from, spare, to);
        game.pick(from);
        game.pick(to);
        solve(game, n - 1, spare, to, from);
    }
    solve(&mut game, 3, 0, 2, 1);
    assert_eq!(game.towers[2], vec![3, 2, 1]);
    assert_eq!(game.history.len(), 7);
}

#[test]
fn coding_executes_generated_routes_and_catches_collisions() {
    let mut rng = StdRng::seed_from_u64(73);
    for n in 4..=6 {
        for i in 0..80 {
            let level = i % if n == 4 { 5 } else { 10 } + 1;
            let (blocked, program) = coding_board(&mut rng, n, 0.4, level);
            let mut game = Coding {
                n,
                blocked,
                program,
                robot: 0,
                step: 0,
                running: true,
                clock: 0.0,
            };
            for _ in 0..game.program.len() {
                assert_eq!(game.advance(), Outcome::Changed);
            }
            assert_eq!(game.advance(), Outcome::Solved);
        }
    }
    let mut game = Coding {
        n: 3,
        blocked: vec![false; 9],
        program: vec![Direction::Left],
        robot: 0,
        step: 0,
        running: true,
        clock: 0.0,
    };
    assert!(matches!(game.advance(), Outcome::Mistake(_)));
    assert!(!game.running);
}

#[test]
fn detective_requires_both_features_and_ignores_repeated_marks() {
    let target = Feature { shape: 0, color: 1 };
    let mut game = Challenge::Detective(Detective {
        cols: 2,
        rows: 2,
        target,
        items: vec![
            target,
            Feature { shape: 1, color: 1 },
            Feature { shape: 0, color: 2 },
            target,
        ],
        found: vec![false; 4],
    });
    assert!(matches!(
        game.act(Action::Pick(1), &mut 0),
        Outcome::Mistake(_)
    ));
    assert!(matches!(
        game.act(Action::Pick(2), &mut 0),
        Outcome::Mistake(_)
    ));
    assert_eq!(game.act(Action::Pick(0), &mut 0), Outcome::Changed);
    assert_eq!(game.act(Action::Pick(0), &mut 0), Outcome::Quiet);
    assert_eq!(game.act(Action::Pick(3), &mut 0), Outcome::Solved);
}

#[test]
fn sequence_answers_and_weight_selection_use_the_actual_choices() {
    let mut pattern = Challenge::Pattern(Pattern {
        sequence: vec![2, 4, 6, 8, 10],
        options: vec![11, 13, 12, 14],
        answer: 12,
        numeric: true,
    });
    assert!(matches!(
        pattern.act(Action::Pick(0), &mut 0),
        Outcome::Mistake(_)
    ));
    assert_eq!(pattern.act(Action::Pick(2), &mut 0), Outcome::Solved);
    let mut balance = Challenge::Balance(Balance {
        weights: vec![1, 2, 3, 4, 5, 6],
        selected: vec![false; 6],
        target: 4,
    });
    balance.act(Action::Pick(0), &mut 0);
    assert!(matches!(
        balance.act(Action::Secondary, &mut 0),
        Outcome::Mistake(_)
    ));
    balance.act(Action::Pick(2), &mut 0);
    assert_eq!(balance.act(Action::Secondary, &mut 0), Outcome::Solved);
    balance.act(Action::Pick(2), &mut 0);
    assert!(matches!(
        balance.act(Action::Secondary, &mut 0),
        Outcome::Mistake(_)
    ));
}

#[test]
fn corner_lights_do_not_wrap_and_undo_restores_board() {
    let mut board = vec![false; 9];
    toggle_cross(&mut board, 3, 0);
    assert_eq!(
        board,
        vec![true, true, false, true, false, false, false, false, false]
    );
    let mut game = Challenge::Lights(Lights {
        n: 3,
        on: board.clone(),
        history: vec![],
    });
    game.act(Action::Pick(8), &mut 0);
    game.act(Action::Secondary, &mut 0);
    if let Challenge::Lights(g) = &game {
        assert_eq!(g.on, board);
    }
    assert_eq!(game.act(Action::Pick(0), &mut 0), Outcome::Solved);
}

#[test]
fn rotation_buttons_and_keyboard_can_reach_the_target() {
    let target = vec![true, true, false, false, false, false, false, false, true];
    let mut game = Challenge::Rotation(Rotation {
        n: 3,
        current: rotate(&target, 3),
        target,
    });
    assert!(matches!(
        game.act(Action::Primary, &mut 0),
        Outcome::Mistake(_)
    ));
    game.act(Action::Pick(0), &mut 0);
    assert_eq!(game.act(Action::Primary, &mut 0), Outcome::Solved);
}

#[test]
fn balance_levels_require_combinations_even_when_a_heavy_piece_exists() {
    let mut rng = StdRng::seed_from_u64(271);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            for _ in 0..32 {
                let Challenge::Balance(g) = Challenge::new(GameKind::Balance, level, age, &mut rng)
                else {
                    unreachable!()
                };
                let min = (1u32..1 << g.weights.len())
                    .filter(|&mask| {
                        g.weights
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| mask & (1 << i) != 0)
                            .map(|(_, w)| u16::from(*w))
                            .sum::<u16>()
                            == g.target
                    })
                    .map(u32::count_ones)
                    .min();
                let wanted = if age.is_junior() {
                    [2, 2, 2, 3, 3, 3, 3, 4, 4, 4]
                } else {
                    [2, 3, 3, 3, 4, 4, 4, 5, 5, 5]
                };
                assert_eq!(
                    min,
                    Some(wanted[level as usize - 1]),
                    "level {level}, {g:?}"
                );
            }
        }
    }
}

#[test]
fn late_patterns_include_repeated_shapes_and_no_fixed_numeric_answer_rank() {
    let mut rng = StdRng::seed_from_u64(97);
    let mut repeat = false;
    let mut ranks = std::collections::HashSet::new();
    for level in 4..=10 {
        for _ in 0..12 {
            let Challenge::Pattern(figures) =
                Challenge::new(GameKind::Pattern, level, AgeTier::Junior, &mut rng)
            else {
                unreachable!()
            };
            repeat |= figures.sequence.windows(2).any(|pair| pair[0] == pair[1]);
            let Challenge::Pattern(numbers) =
                Challenge::new(GameKind::Pattern, level, AgeTier::Senior, &mut rng)
            else {
                unreachable!()
            };
            ranks.insert(
                numbers
                    .options
                    .iter()
                    .filter(|&&n| n < numbers.answer)
                    .count(),
            );
        }
    }
    assert!(repeat);
    assert_eq!(ranks.len(), 4);
}

#[test]
fn later_light_puzzles_cannot_be_solved_by_one_or_two_random_clicks() {
    let mut rng = StdRng::seed_from_u64(555);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 5..=10 {
            for _ in 0..24 {
                let Challenge::Lights(g) =
                    Challenge::new(GameKind::LightsOut, level, age, &mut rng)
                else {
                    unreachable!()
                };
                for i in 0..g.on.len() {
                    let mut on = g.on.clone();
                    toggle_cross(&mut on, g.n, i);
                    assert!(on.contains(&true), "level {level}");
                    for j in i + 1..g.on.len() {
                        toggle_cross(&mut on, g.n, j);
                        assert!(on.contains(&true), "level {level}");
                        toggle_cross(&mut on, g.n, j);
                    }
                }
            }
        }
    }
}

#[test]
fn trail_rejects_jumps_wrapping_and_revisits_and_can_undo_a_dead_end() {
    let mut game = Challenge::StarTrail(activities::StarTrail {
        n: 3,
        open: vec![true, true, true, true, true, false, false, false, false],
        total: 5,
        path: vec![2],
        hint: None,
    });
    let mut cursor = 0;
    for action in [Action::Pick(0), Action::Pick(3), Action::Pick(5)] {
        assert!(matches!(game.act(action, &mut cursor), Outcome::Mistake(_)));
    }
    game.act(Action::Move(-1, 0), &mut cursor);
    assert!(matches!(
        game.act(Action::Pick(2), &mut cursor),
        Outcome::Mistake(_)
    ));
    game.act(Action::Secondary, &mut cursor);
    assert!(matches!(&game, Challenge::StarTrail(g) if g.path == [2]));
    assert_eq!(game.act(Action::Pick(9), &mut cursor), Outcome::Quiet);

    let mut game = Challenge::StarTrail(activities::StarTrail {
        n: 3,
        open: vec![true; 9],
        total: 9,
        path: vec![0, 1, 4, 7],
        hint: None,
    });
    game.act(Action::Primary, &mut cursor);
    assert!(matches!(&game, Challenge::StarTrail(g) if g.hint == Some(4)));
    game.act(Action::Secondary, &mut cursor);
    assert!(matches!(&game, Challenge::StarTrail(g) if g.hint.is_none() && g.head() == 4));
}

#[test]
fn trail_hints_lead_to_all_stars_and_never_move_the_turtle() {
    let mut rng = StdRng::seed_from_u64(113);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            let mut game = Challenge::new(GameKind::StarTrail, level, age, &mut rng);
            let mut cursor = 0;
            for steps in 1.. {
                assert_eq!(game.act(Action::Primary, &mut cursor), Outcome::Changed);
                let Challenge::StarTrail(g) = &game else {
                    unreachable!()
                };
                assert_eq!(g.path.len(), steps);
                let next = g.hint.expect("起点和每个提示都能走通");
                let last = steps + 1 == g.total;
                let result = game.act(Action::Pick(next), &mut cursor);
                if last {
                    assert_eq!(result, Outcome::Solved);
                    break;
                }
                assert_eq!(result, Outcome::Changed);
            }
        }
    }
}

#[test]
fn pipes_require_matching_ports_and_water_must_reach_every_pipe() {
    use Direction::*;
    let straight = Some([Left, Right]);
    let mut game = Challenge::Pipes(activities::Pipes {
        n: 2,
        start: 0,
        end: 1,
        cells: vec![straight, Some([Up, Down]), None, None],
    });
    let mut cursor = 0;
    assert!(
        matches!(&game, Challenge::Pipes(g) if g.flow() == (vec![true, false, false, false], false))
    );
    assert_eq!(game.act(Action::Pick(2), &mut cursor), Outcome::Quiet);
    assert_eq!(cursor, 0);
    assert_eq!(game.act(Action::Pick(1), &mut cursor), Outcome::Solved);
    if let Challenge::Pipes(g) = &mut game {
        g.cells[2] = Some([Up, Left]);
        assert!(!g.flow().1);
    }
    assert_eq!(game.act(Action::Secondary, &mut cursor), Outcome::Changed);
    assert!(matches!(&game, Challenge::Pipes(g) if g.cells[1] == Some([Up, Down])));
}

#[test]
fn shells_block_early_guesses_replay_the_same_swaps_and_track_the_hidden_star() {
    let mut rng = StdRng::seed_from_u64(502);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            let mut game = Challenge::new(GameKind::Shells, level, age, &mut rng);
            let Challenge::Shells(g) = &game else {
                unreachable!()
            };
            let mut slots: Vec<_> = (0..g.count).collect();
            for &(a, b) in &g.swaps {
                slots.swap(a, b);
            }
            let answer = slots.iter().position(|&s| s == g.start).unwrap();
            let wrong = (answer + 1) % g.count;
            let swaps = g.swaps.clone();
            let mut cursor = 0;
            assert_eq!(game.act(Action::Pick(answer), &mut cursor), Outcome::Quiet);
            game.tick(30.0);
            assert_eq!(game.act(Action::Secondary, &mut cursor), Outcome::Changed);
            assert!(matches!(&game, Challenge::Shells(g) if g.swaps == swaps && g.watching()));
            game.tick(30.0);
            assert!(matches!(
                game.act(Action::Pick(wrong), &mut cursor),
                Outcome::Mistake(_)
            ));
            assert_eq!(game.act(Action::Pick(answer), &mut cursor), Outcome::Quiet);
            game.tick(30.0);
            assert_eq!(game.act(Action::Pick(answer), &mut cursor), Outcome::Solved);
        }
    }
}

#[test]
fn fish_rounds_vary_the_picture_and_never_repeat_an_answer_three_times() {
    let mut rng = StdRng::seed_from_u64(990);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            let mut school = Challenge::new(GameKind::FishFocus, level, age, &mut rng);
            let mut previous = None;
            for _ in 0..50 {
                let next = school.next_round(GameKind::FishFocus, level, age, &mut rng);
                let (Challenge::FishFocus(a), Challenge::FishFocus(b)) = (&school, &next) else {
                    unreachable!()
                };
                assert!(a.focus != b.focus || a.fish != b.fish);
                if previous == Some(a.fish[a.focus]) {
                    assert_ne!(a.fish[a.focus], b.fish[b.focus]);
                }
                previous = Some(a.fish[a.focus]);
                school = next;
            }
        }
    }
}

#[test]
fn fish_follow_only_the_ring_and_shadows_require_the_exact_set() {
    let mut rng = StdRng::seed_from_u64(381);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            let mut game = Challenge::new(GameKind::FishFocus, level, age, &mut rng);
            let Challenge::FishFocus(g) = &game else {
                unreachable!()
            };
            let direction = g.fish[g.focus];
            let wrong = g.choices.iter().position(|&d| d != direction).unwrap();
            let mut cursor = 0;
            assert!(matches!(
                game.act(Action::Pick(wrong), &mut cursor),
                Outcome::Mistake(_)
            ));
            let (dx, dy) = direction.delta();
            game.act(Action::Move(dx, dy), &mut cursor);
            assert_eq!(game.act(Action::Primary, &mut cursor), Outcome::Solved);

            let mut game = Challenge::new(GameKind::Shadows, level, age, &mut rng);
            let Challenge::Shadows(g) = &game else {
                unreachable!()
            };
            let targets = g.targets.clone();
            let extra = (0..g.tokens.len()).find(|i| !targets.contains(i)).unwrap();
            assert!(matches!(
                game.act(Action::Secondary, &mut cursor),
                Outcome::Mistake(_)
            ));
            for i in targets {
                game.act(Action::Pick(i), &mut cursor);
            }
            game.act(Action::Pick(extra), &mut cursor);
            assert!(matches!(
                game.act(Action::Secondary, &mut cursor),
                Outcome::Mistake(_)
            ));
            game.act(Action::Pick(extra), &mut cursor);
            assert_eq!(game.act(Action::Secondary, &mut cursor), Outcome::Solved);
        }
    }
}

#[test]
fn fruit_sort_rejects_mismatches_full_baskets_and_undo_restores_the_top_fruit() {
    let mut game = Challenge::FruitSort(activities::FruitSort {
        baskets: vec![vec![0, 1], vec![1, 0], vec![]],
        capacity: 2,
        held: None,
        history: vec![],
    });
    let mut pick = |i| game.act(Action::Pick(i), &mut 0);
    pick(0);
    assert!(matches!(pick(1), Outcome::Mistake(_)));
    pick(2);
    pick(1);
    assert!(matches!(pick(2), Outcome::Mistake(_)));
    pick(0);
    game.act(Action::Secondary, &mut 0);
    assert!(
        matches!(&game, Challenge::FruitSort(g) if g.baskets == [vec![0], vec![1, 0], vec![1]])
    );
    for i in [1, 0, 2] {
        game.act(Action::Pick(i), &mut 0);
    }
    assert_eq!(game.act(Action::Pick(1), &mut 0), Outcome::Solved);
}

#[test]
fn generated_pipes_can_be_connected_using_only_clockwise_clicks() {
    use Direction::*;
    let mut rng = StdRng::seed_from_u64(732);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            for _ in 0..16 {
                let mut game = Challenge::new(GameKind::Pipes, level, age, &mut rng);
                let Challenge::Pipes(board) = game.clone() else {
                    unreachable!()
                };
                let mut row = board.start / board.n;
                let mut result = Outcome::Quiet;
                // 从每列实际占用的格子还原路线，无需知道打乱时转了哪些管子。
                for x in 0..board.n {
                    let mut rows: Vec<_> = (0..board.n)
                        .filter(|y| board.cells[y * board.n + x].is_some())
                        .collect();
                    if rows[0] != row {
                        rows.reverse();
                    }
                    assert_eq!(rows[0], row);
                    let vertical = if row > *rows.last().unwrap() {
                        Up
                    } else {
                        Down
                    };
                    for (i, &y) in rows.iter().enumerate() {
                        let entry = if i == 0 {
                            Left
                        } else if vertical == Up {
                            Down
                        } else {
                            Up
                        };
                        let exit = if i + 1 == rows.len() { Right } else { vertical };
                        let at = y * board.n + x;
                        for _ in 0..3 {
                            let Challenge::Pipes(g) = &game else {
                                unreachable!()
                            };
                            let ports = g.cells[at].unwrap();
                            if ports.contains(&entry) && ports.contains(&exit) {
                                break;
                            }
                            result = game.act(Action::Pick(at), &mut 0);
                        }
                        row = y;
                    }
                }
                assert_eq!(result, Outcome::Solved);
            }
        }
    }
}

#[test]
fn forest_baskets_can_be_sorted_through_legal_moves_only() {
    fn solve(
        game: &activities::FruitSort,
        seen: &mut std::collections::HashSet<Vec<Vec<usize>>>,
    ) -> bool {
        let mut key = game.baskets.clone();
        key.sort();
        if !seen.insert(key) {
            return false;
        }
        for (from, src) in game.baskets.iter().enumerate() {
            if src.is_empty() {
                continue;
            }
            for (to, dst) in game.baskets.iter().enumerate() {
                if from == to
                    || dst.len() == game.capacity
                    || (!dst.is_empty() && dst.last() != src.last())
                {
                    continue;
                }
                if dst.is_empty() && src.iter().all(|&f| f == src[0]) {
                    continue;
                }
                let mut next = game.clone();
                assert_eq!(next.pick(from, false), Outcome::Changed);
                if next.pick(to, false) == Outcome::Solved {
                    return true;
                }
                if solve(&next, seen) {
                    return true;
                }
            }
        }
        false
    }
    let mut rng = StdRng::seed_from_u64(191);
    for age in [AgeTier::Junior, AgeTier::Senior] {
        for level in 1..=10 {
            for _ in 0..12 {
                let Challenge::FruitSort(g) =
                    Challenge::new(GameKind::FruitSort, level, age, &mut rng)
                else {
                    unreachable!()
                };
                assert!(g.history.is_empty());
                assert!(solve(&g, &mut Default::default()), "{age:?} {level} {g:?}");
            }
        }
    }
}

#[test]
fn clicking_an_empty_stack_with_remove_still_moves_the_visible_cursor() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ActionState>()
        .init_resource::<SaveData>()
        .init_resource::<NextState<AppState>>()
        .add_message::<PlaySfx>()
        .insert_resource(GamePointer {
            pos: Some(Vec2::new(269., 41.)),
            right: true,
            ..default()
        })
        .insert_resource(GameSession {
            kind: GameKind::Blocks,
            level: 1,
            score: 0,
            lives: 3,
            paused: false,
            finished: false,
            won: false,
            status: String::new(),
        })
        .add_systems(Startup, |mut commands: Commands| {
            setup_stage(&mut commands, GameKind::Blocks, 1, AgeTier::Junior);
        })
        .add_systems(
            Update,
            (
                |mut stage: ResMut<TrainingStage>| {
                    stage.started = true;
                    stage.dirty = false;
                },
                input,
            )
                .chain(),
        );
    app.update();
    let stage = app.world().resource::<TrainingStage>();
    assert_eq!(stage.cursor, 1);
    assert!(stage.dirty);
}
