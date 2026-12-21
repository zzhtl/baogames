use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};
use crate::game::model::{GameKind, GameSession};
use crate::game::pointer::GamePointer;
use crate::game::storybook::StoryArt;

use super::super::components::*;
use super::super::constants::*;
use super::super::geometry::{aabb_overlap, tile_center, world_to_tile};
use super::super::levels::Cell;
use super::super::resources::{BMControls, BMStage};
use super::super::setup::spawn_bm_bomb;

pub fn bm_sample_input(
    players: Query<(&BMPlayer, &Transform)>,
    pointer: Res<GamePointer>,
    actions: Res<ActionState>,
    session: Res<GameSession>,
    mut controls: ResMut<BMControls>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        controls.clear();
        return;
    }
    let field = Rect::from_center_size(
        Vec2::new(BM_OFFSET_X, BM_OFFSET_Y),
        Vec2::new(BM_PLAY_W, BM_PLAY_H),
    );
    let p1 = PlayerSlot::One;
    if let Some((_, tr)) = players.iter().find(|(p, _)| p.id == 0) {
        let movement = actions.movement(p1);
        let here = world_to_tile(tr.translation.truncate());
        let place = actions.just_pressed(p1, InputAction::Primary)
            || pointer.right
            || pointer.click.is_some_and(|pos| world_to_tile(pos) == here);
        if movement != Vec2::ZERO || place {
            controls.destination = None;
            controls.route.clear();
        } else if (pointer.moved || pointer.click.is_some())
            && let Some(pos) = pointer.held.filter(|&p| field.contains(p))
        {
            let cell = world_to_tile(pos);
            if controls.route.first() != Some(&cell) {
                controls.destination = Some(cell);
            }
        }
        controls.sample(
            p1,
            movement,
            place,
            actions.just_pressed(p1, InputAction::Secondary)
                || pointer.action == Some(InputAction::Secondary),
        );
    } else {
        controls.destination = None;
        controls.route.clear();
    }
    let p2 = PlayerSlot::Two;
    controls.sample(
        p2,
        actions.movement(p2),
        actions.just_pressed(p2, InputAction::Primary)
            || pointer.action == Some(InputAction::Primary),
        actions.just_pressed(p2, InputAction::Secondary),
    );
}

// 只在点击新目的地时寻路。逆序保存路径，走到格子中心再转向。
fn walk_route(start: Cell, target: Cell, blocked: impl Fn(Cell) -> bool) -> Vec<Cell> {
    let mut queue = std::collections::VecDeque::from([start]);
    let mut parent = [[None; BM_ROWS as usize]; BM_COLS as usize];
    parent[start.0 as usize][start.1 as usize] = Some(start);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == target {
            let mut route = vec![target];
            let mut cell = target;
            while cell != start {
                cell = parent[cell.0 as usize][cell.1 as usize].expect("已访问的格子有前驱");
                route.push(cell);
            }
            return route;
        }
        for (c, r) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if !(1..BM_COLS - 1).contains(&c) || !(1..BM_ROWS - 1).contains(&r) || blocked((c, r)) {
                continue;
            }
            let prev = &mut parent[c as usize][r as usize];
            if prev.is_none() {
                *prev = Some((x, y));
                queue.push_back((c, r));
            }
        }
    }
    Vec::new()
}

pub fn bm_player_input(
    art: Res<StoryArt>,
    mut commands: Commands,
    time: Res<Time>,
    mut controls: ResMut<BMControls>,
    session: Res<GameSession>,
    mut stage: ResMut<BMStage>,
    mut players: Query<(Entity, &mut Transform, &mut BMPlayer)>,
    hard_walls: Query<&BMTilePos, With<BMHardWall>>,
    soft_walls: Query<&BMTilePos, With<BMSoftWall>>,
    mut bombs: Query<(Entity, &mut BMBomb, &BMTilePos)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    let delta = time.delta_secs();
    if !stage.two_player && controls.take_place(1) {
        stage.two_player = true;
        stage.p2_lives = 3;
        commands.remove_resource::<crate::common::input::ArrowShortcuts>();
        stage.notify("伙伴加入了！两个人共用任务进度");
    }
    stage.feedback_left = (stage.feedback_left - delta).max(0.);
    stage.time_left = (stage.time_left - delta).max(0.0);
    if stage.p1_respawn > 0.0 {
        stage.p1_respawn = (stage.p1_respawn - delta).max(0.0);
    }
    if stage.p2_respawn > 0.0 {
        stage.p2_respawn = (stage.p2_respawn - delta).max(0.0);
    }

    // 网格映射
    let mut blocked = vec![vec![false; BM_ROWS as usize]; BM_COLS as usize];
    for tp in &hard_walls {
        if (0..BM_COLS).contains(&tp.col) && (0..BM_ROWS).contains(&tp.row) {
            blocked[tp.col as usize][tp.row as usize] = true;
        }
    }
    for tp in &soft_walls {
        if (0..BM_COLS).contains(&tp.col) && (0..BM_ROWS).contains(&tp.row) {
            blocked[tp.col as usize][tp.row as usize] = true;
        }
    }
    let bomb_meta: Vec<(Entity, i32, i32, Option<Entity>, bool)> = bombs
        .iter()
        .map(|(e, b, tp)| (e, tp.col, tp.row, b.owner, b.remote))
        .collect();
    let bomb_tiles: Vec<(Entity, i32, i32)> = bomb_meta
        .iter()
        .map(|(e, c, r, _, _)| (*e, *c, *r))
        .collect();

    let mut occupied_bomb_cells: std::collections::HashSet<(i32, i32)> =
        bomb_tiles.iter().map(|(_, c, r)| (*c, *r)).collect();

    let mut place_requests: Vec<(Entity, i32, i32, i32, bool)> = Vec::new();
    let mut detonate_requests: Vec<Entity> = Vec::new();

    for (entity, mut tf, mut player) in &mut players {
        player.place_cd = (player.place_cd - delta).max(0.0);
        player.detonate_cd = (player.detonate_cd - delta).max(0.0);
        if player.invuln > 0.0 {
            player.invuln = (player.invuln - delta).max(0.0);
        }

        let pos = tf.translation.truncate();
        let mut movement = controls.movement(player.id);
        if player.id == 0 {
            if let Some(target) = controls.destination.take() {
                controls.route = walk_route(world_to_tile(pos), target, |(c, r)| {
                    blocked[c as usize][r as usize]
                        || (!player.bomb_pass && occupied_bomb_cells.contains(&(c, r)))
                });
                if controls.route.is_empty() {
                    stage.notify("这里走不通，先炸开红砖或换条路");
                }
            }
            while let Some(&(c, r)) = controls.route.last() {
                let offset = tile_center(c, r) - pos;
                if offset.length() > player.speed() * delta {
                    movement = offset;
                    break;
                }
                controls.route.pop();
            }
        }
        let direction = Dir4::from_input(movement);
        let dir = direction.map(Dir4::vec).unwrap_or(Vec2::ZERO);
        let place_requested = controls.take_place(player.id);
        let detonate_requested = controls.take_detonate(player.id);
        if let Some(direction) = direction {
            player.facing = direction;
        }

        let speed = player.speed();

        let target_pos = move_with_collision(
            pos,
            dir,
            speed,
            delta,
            &blocked,
            &bomb_tiles,
            player.bomb_pass,
        );

        tf.translation.x = target_pos.x;
        tf.translation.y = target_pos.y;
        player.moving = target_pos.distance_squared(pos) > 0.001;
        if player.moving {
            player.motion_t += delta;
        }

        if player.id == 0 && !player.moving && !controls.route.is_empty() {
            controls.route.clear();
        }

        // 放炸弹
        if place_requested && player.place_cd <= 0.0 && player.bombs_alive < player.max_bombs {
            let (pc, pr) = world_to_tile(target_pos);
            if !occupied_bomb_cells.contains(&(pc, pr)) && !blocked[pc as usize][pr as usize] {
                place_requests.push((entity, pc, pr, player.bomb_range, player.remote));
                occupied_bomb_cells.insert((pc, pr));
                player.place_cd = BM_PLACE_CD;
            }
        }

        // 遥控引爆：只能引爆自己拥有的、最早放下的一颗遥控炸弹
        if detonate_requested && player.remote && player.detonate_cd <= 0.0 {
            if let Some((bomb_e, _, _, _, _)) = bomb_meta
                .iter()
                .find(|(_, _, _, owner, remote)| *remote && *owner == Some(entity))
            {
                detonate_requests.push(*bomb_e);
                player.detonate_cd = 0.18;
            }
        }
    }

    // 实际放置炸弹
    for (owner, c, r, range, remote) in place_requests {
        spawn_bm_bomb(&mut commands, &art, c, r, range, Some(owner), remote);
        sfx.write(PlaySfx(SfxKind::Place));
        if let Ok((_e, _, mut p)) = players.get_mut(owner) {
            p.bombs_alive += 1;
        }
    }
    // 远程引爆：直接把对应炸弹标记为已触发
    for e in detonate_requests {
        if let Ok((_, mut bomb, _)) = bombs.get_mut(e) {
            bomb.triggered = true;
        }
    }
}

fn move_with_collision(
    pos: Vec2,
    dir: Vec2,
    speed: f32,
    delta: f32,
    blocked: &[Vec<bool>],
    bombs: &[(Entity, i32, i32)],
    bomb_pass: bool,
) -> Vec2 {
    let half = (BM_PLAYER_SIZE - 4.0) * 0.5;
    let pmin = Vec2::new(
        BM_OFFSET_X - BM_PLAY_W * 0.5 + half + 1.0,
        BM_OFFSET_Y - BM_PLAY_H * 0.5 + half + 1.0,
    );
    let pmax = Vec2::new(
        BM_OFFSET_X + BM_PLAY_W * 0.5 - half - 1.0,
        BM_OFFSET_Y + BM_PLAY_H * 0.5 - half - 1.0,
    );

    let collide = |p: Vec2| -> bool {
        let half_v = Vec2::splat(half);
        // 网格阻挡：用四角分别求所属 tile，再对网格范围取 min/max
        let corners = [
            p + Vec2::new(-half_v.x, -half_v.y),
            p + Vec2::new(half_v.x, -half_v.y),
            p + Vec2::new(-half_v.x, half_v.y),
            p + Vec2::new(half_v.x, half_v.y),
        ];
        let mut cmin = i32::MAX;
        let mut cmax = i32::MIN;
        let mut rmin = i32::MAX;
        let mut rmax = i32::MIN;
        for cp in corners {
            let (cc, rr) = world_to_tile(cp);
            cmin = cmin.min(cc);
            cmax = cmax.max(cc);
            rmin = rmin.min(rr);
            rmax = rmax.max(rr);
        }
        for c in cmin..=cmax {
            for r in rmin..=rmax {
                if !(0..BM_COLS).contains(&c) || !(0..BM_ROWS).contains(&r) {
                    return true;
                }
                if blocked[c as usize][r as usize] {
                    let cell_pos = tile_center(c, r);
                    if aabb_overlap(p, Vec2::splat(half * 2.0), cell_pos, Vec2::splat(BM_TILE - 1.0)) {
                        return true;
                    }
                }
            }
        }
        // 放弹者、同格伙伴和复活的角色都可以离开脚下的炸弹。离开后不能再穿回去。
        if !bomb_pass {
            for (_, c, r) in bombs {
                let center = tile_center(*c, *r);
                let overlaps = |point| {
                    aabb_overlap(
                        point,
                        Vec2::splat(half * 2.),
                        center,
                        Vec2::splat(BM_BOMB_SIZE - 6.),
                    )
                };
                if !overlaps(pos) && overlaps(p) {
                    return true;
                }
            }
        }
        false
    };

    let mut new_pos = pos;
    let dx = dir.x * speed * delta;
    let dy = dir.y * speed * delta;
    let abs_dx = dx.abs();
    let abs_dy = dy.abs();
    let move_x = abs_dx > 1e-3;
    let move_y = abs_dy > 1e-3;
    let cardinal_x = move_x && !move_y;
    let cardinal_y = move_y && !move_x;
    let snap_step = speed * delta;

    // 计算朝当前 tile 中心吸附（仅单轴移动时使用），返回偏移量
    let snap_to_row_center = |p: Vec2| -> f32 {
        let (_, row) = world_to_tile(p);
        let row_y = tile_center(0, row).y;
        let diff = row_y - p.y;
        if diff.abs() < 0.5 {
            0.0
        } else if diff.abs() < snap_step {
            diff
        } else {
            diff.signum() * snap_step
        }
    };
    let snap_to_col_center = |p: Vec2| -> f32 {
        let (col, _) = world_to_tile(p);
        let col_x = tile_center(col, 0).x;
        let diff = col_x - p.x;
        if diff.abs() < 0.5 {
            0.0
        } else if diff.abs() < snap_step {
            diff
        } else {
            diff.signum() * snap_step
        }
    };

    // X 方向
    if move_x {
        let snap_y = if cardinal_x { snap_to_row_center(new_pos) } else { 0.0 };
        let target_x = (new_pos.x + dx).clamp(pmin.x, pmax.x);
        let try_combo = Vec2::new(target_x, (new_pos.y + snap_y).clamp(pmin.y, pmax.y));
        if !collide(try_combo) {
            new_pos = try_combo;
        } else {
            let try_x = Vec2::new(target_x, new_pos.y);
            if !collide(try_x) {
                new_pos = try_x;
            } else if cardinal_x {
                // 撞墙时尝试更大幅度的角落贴边，最大半个 tile
                let (_, row) = world_to_tile(new_pos);
                let row_y = tile_center(0, row).y;
                let diff = row_y - new_pos.y;
                if diff.abs() > 0.5 && diff.abs() < BM_TILE * 0.5 {
                    let step = diff.signum() * snap_step;
                    let nudged_y = if step.abs() > diff.abs() {
                        row_y
                    } else {
                        new_pos.y + step
                    };
                    let candidate = Vec2::new(target_x, nudged_y).clamp(pmin, pmax);
                    if !collide(candidate) {
                        new_pos = candidate;
                    }
                }
            }
        }
    }

    // Y 方向
    if move_y {
        let snap_x = if cardinal_y { snap_to_col_center(new_pos) } else { 0.0 };
        let target_y = (new_pos.y + dy).clamp(pmin.y, pmax.y);
        let try_combo = Vec2::new((new_pos.x + snap_x).clamp(pmin.x, pmax.x), target_y);
        if !collide(try_combo) {
            new_pos = try_combo;
        } else {
            let try_y = Vec2::new(new_pos.x, target_y);
            if !collide(try_y) {
                new_pos = try_y;
            } else if cardinal_y {
                let (col, _) = world_to_tile(new_pos);
                let col_x = tile_center(col, 0).x;
                let diff = col_x - new_pos.x;
                if diff.abs() > 0.5 && diff.abs() < BM_TILE * 0.5 {
                    let step = diff.signum() * snap_step;
                    let nudged_x = if step.abs() > diff.abs() {
                        col_x
                    } else {
                        new_pos.x + step
                    };
                    let candidate = Vec2::new(nudged_x, target_y).clamp(pmin, pmax);
                    if !collide(candidate) {
                        new_pos = candidate;
                    }
                }
            }
        }
    }

    new_pos.clamp(pmin, pmax)
}

#[test]
fn a_partner_or_respawning_player_can_also_step_off_a_bomb() {
    let start = tile_center(2, 3);
    let walls = vec![vec![false; BM_ROWS as usize]; BM_COLS as usize];
    let bombs = [(Entity::PLACEHOLDER, 2, 3)];
    let next = move_with_collision(start, Vec2::X, 100., 1. / 60., &walls, &bombs, false);
    assert!(next.x > start.x);
    let outside = start + Vec2::X * 22.;
    assert_eq!(
        move_with_collision(outside, Vec2::NEG_X, 100., 1. / 60., &walls, &bombs, false),
        outside
    );
}

#[test]
fn clicks_route_around_stone_and_do_not_cross_a_blocked_door() {
    let path = walk_route((1, 1), (3, 1), |p| p == (2, 1));
    assert_eq!(path, [(3, 1), (3, 2), (2, 2), (1, 2), (1, 1)]);
    assert!(walk_route((1, 1), (3, 1), |(x, _)| x == 2).is_empty());
}
