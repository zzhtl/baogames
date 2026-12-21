use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::game::model::AgeTier;

use super::constants::*;
use super::generator::{cell_to_tile, distances, generate, pick_key_tile, switches, tile_dims};

fn floors(walls: &[bool]) -> usize {
    walls.iter().filter(|wall| !**wall).count()
}

/// 完美迷宫 = 一棵树：房间 c×r，可通行瓦片恰好 c·r 个房间 + (c·r−1) 条通道。
/// 数目对得上就说明既没有环、也没有断开的区域。
#[test]
fn generated_mazes_are_perfect() {
    let mut rng = StdRng::seed_from_u64(101);
    for (cw, ch) in [(2, 2), (4, 3), (7, 5), (10, 7)] {
        for _ in 0..5 {
            let walls = generate(cw, ch, &mut rng);
            let (w, h) = tile_dims(cw, ch);
            assert_eq!(walls.len(), w * h);
            assert_eq!(
                floors(&walls),
                2 * cw * ch - 1,
                "{cw}×{ch} 的可通行瓦片数不对，说明有环或有断开的区域"
            );
        }
    }
}

#[test]
fn every_room_is_reachable_from_the_entrance() {
    let mut rng = StdRng::seed_from_u64(103);
    for (cw, ch) in [(4, 3), (8, 6), (10, 7)] {
        let walls = generate(cw, ch, &mut rng);
        let (w, h) = tile_dims(cw, ch);
        let dist = distances(&walls, w, h, cell_to_tile(0, 0));
        let reached = dist.iter().filter(|d| d.is_some()).count();
        assert_eq!(reached, floors(&walls), "{cw}×{ch} 有走不到的地面");
        let exit = cell_to_tile(cw - 1, ch - 1);
        assert!(dist[exit.1 * w + exit.0].is_some(), "{cw}×{ch} 走不到出口");
    }
}

#[test]
fn the_outer_border_is_always_solid() {
    let mut rng = StdRng::seed_from_u64(107);
    let (cw, ch) = (6, 4);
    let walls = generate(cw, ch, &mut rng);
    let (w, h) = tile_dims(cw, ch);
    for x in 0..w {
        assert!(walls[x], "上边界破了");
        assert!(walls[(h - 1) * w + x], "下边界破了");
    }
    for y in 0..h {
        assert!(walls[y * w], "左边界破了");
        assert!(walls[y * w + w - 1], "右边界破了");
    }
}

/// 钥匙不能顺路就捡到：它到起点、到出口的距离都要有一定量。
#[test]
fn the_key_is_placed_away_from_both_ends() {
    let mut rng = StdRng::seed_from_u64(109);
    for (cw, ch) in [(6, 5), (8, 6), (10, 7)] {
        let walls = generate(cw, ch, &mut rng);
        let (w, h) = tile_dims(cw, ch);
        let start = cell_to_tile(0, 0);
        let exit = cell_to_tile(cw - 1, ch - 1);
        let key = pick_key_tile(&walls, w, h, start, exit).expect("应该能放下钥匙");
        assert_ne!(key, start);
        assert_ne!(key, exit);
        assert!(!walls[key.1 * w + key.0], "钥匙掉进墙里了");
        let from_start = distances(&walls, w, h, start)[key.1 * w + key.0].unwrap();
        let from_exit = distances(&walls, w, h, exit)[key.1 * w + key.0].unwrap();
        assert!(from_start >= 4 && from_exit >= 4, "钥匙离两端太近：{from_start}/{from_exit}");
    }
}

#[test]
fn junior_tier_caps_the_maze_and_never_uses_fog() {
    for level in 1..=10u8 {
        let (w, h) = cells_for(level, AgeTier::Junior);
        assert!(w <= JUNIOR_MAX_CELLS.0 && h <= JUNIOR_MAX_CELLS.1);
        assert_eq!(fog_radius(level, AgeTier::Junior), None, "低龄档不该开雾");
    }
    assert_eq!(fog_radius(6, AgeTier::Senior), None);
    assert_eq!(fog_radius(7, AgeTier::Senior), Some(FOG_RADIUS));
    assert!(!needs_key(2));
    assert!(needs_key(3));
}

/// 按实际顺序走开关、钥匙和出口，逐段封堵未开启的门。
#[test]
fn every_level_can_be_finished_within_its_time_budget() {
    let mut rng = StdRng::seed_from_u64(113);
    for level in 1..=10u8 {
        for age in [AgeTier::Junior, AgeTier::Senior] {
            let (cw, ch) = cells_for(level, age);
            let (w, h) = tile_dims(cw, ch);
            let start = cell_to_tile(0, 0);
            let exit = cell_to_tile(cw - 1, ch - 1);
            let mut first_colors = [false; 2];
            for _ in 0..32 {
                let walls = generate(cw, ch, &mut rng);
                let key =
                    needs_key(level).then(|| pick_key_tile(&walls, w, h, start, exit).unwrap());
                let gates = switches(&walls, w, level, key, exit, &mut rng);
                assert_eq!(
                    gates.len(),
                    usize::from(level >= 5) + usize::from(level >= 7)
                );
                let mut at = start;
                let mut active = None;
                let mut steps = 0;
                let mut walk = |target: (usize, usize), next: Option<usize>| {
                    let mut blocked = walls.clone();
                    for (id, gate) in gates.iter().enumerate() {
                        let (x, y) = gate.barrier;
                        blocked[y as usize * w + x as usize] = active != Some(id);
                    }
                    let dist = distances(&blocked, w, h, at);
                    steps += dist[target.1 * w + target.0].expect("开关与目标之间必须有通路");
                    at = target;
                    active = next.or(active);
                };
                let pad = |i: usize| {
                    let (x, y) = gates[i].pad;
                    (x as usize, y as usize)
                };
                if let Some(key) = key {
                    let first = gates.iter().position(|gate| {
                        let (x, y) = gate.barrier;
                        (x as usize).abs_diff(key.0) + (y as usize).abs_diff(key.1) == 1
                    });
                    if let Some(first) = first {
                        first_colors[first] = true;
                        if gates.len() == 2 {
                            walk(pad(1 - first), Some(1 - first)); // 先踩错也能换颜色
                        }
                        walk(pad(first), Some(first));
                    }
                    walk(key, None);
                    if gates.len() == 2 {
                        let other = 1 - first.unwrap();
                        walk(pad(other), Some(other));
                    }
                }
                walk(exit, None);
                assert!(time_for(level, age) > steps as f32 * MOVE_COOLDOWN * 3.0);
            }
            if level >= 8 {
                assert_eq!(first_colors, [true, true], "不能靠背开关顺序过关");
            }
        }
    }
}

#[test]
fn junior_tier_gets_more_time_per_room() {
    for level in 1..=10u8 {
        let (jw, jh) = cells_for(level, AgeTier::Junior);
        let (sw, sh) = cells_for(level, AgeTier::Senior);
        let junior = time_for(level, AgeTier::Junior) / (jw * jh) as f32;
        let senior = time_for(level, AgeTier::Senior) / (sw * sh) as f32;
        assert!(junior > senior * 1.4, "第 {level} 关低龄档不够宽松");
    }
}

#[test]
fn collecting_the_key_requires_leaving_the_direct_path() {
    let mut rng = StdRng::seed_from_u64(223);
    for _ in 0..40 {
        let walls = generate(6, 5, &mut rng);
        let (w, h) = tile_dims(6, 5);
        let start = (1, 1);
        let exit = (w - 2, h - 2);
        let (x, y) = pick_key_tile(&walls, w, h, start, exit).unwrap();
        let a = distances(&walls, w, h, start);
        let b = distances(&walls, w, h, exit);
        let direct = a[exit.1 * w + exit.0].unwrap();
        let via_key = a[y * w + x].unwrap() + b[y * w + x].unwrap();
        assert!(via_key >= direct + 4, "直达 {direct}，经过钥匙 {via_key}");
    }
}
