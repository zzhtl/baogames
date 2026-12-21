use bevy::prelude::*;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::render::UiFont;
use crate::game::model::{GameKind, GameSession};
use crate::game::storybook::StoryArt;

use super::super::components::*;
use super::super::constants::BM_BOMB_FUSE;
use super::super::geometry::tile_center;
use super::super::levels::Cell;
use super::super::resources::BMStage;
use super::super::setup::{spawn_bm_exit, spawn_bm_flame, spawn_bm_powerup};

// 预警和实际爆炸使用同一份路径。外圈总是石墙，砖和相邻炸弹只吃一格火焰。
fn blast_cells(origin: Cell, range: i32, hard: &HashSet<Cell>, stops: &HashSet<Cell>) -> Vec<Cell> {
    let mut cells = vec![origin];
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        for step in 1..=range {
            let p = (origin.0 + dx * step, origin.1 + dy * step);
            if hard.contains(&p) {
                break;
            }
            cells.push(p);
            if stops.contains(&p) {
                break;
            }
        }
    }
    cells
}

// 先传播最紧急的状态，连锁中的遥控弹也会继承引爆它的炸弹的预警。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    Remote,
    Counting,
    Imminent,
    Exploding,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct BlastField<'w, 's> {
    warnings: Query<
        'w,
        's,
        (
            &'static BMTilePos,
            &'static mut Visibility,
            &'static mut Sprite,
        ),
        With<BlastWarning>,
    >,
    bombs: Query<'w, 's, (Entity, &'static mut BMBomb, &'static BMTilePos)>,
    hard_walls: Query<'w, 's, &'static BMTilePos, With<BMHardWall>>,
    soft_walls: Query<'w, 's, (Entity, &'static BMTilePos, &'static BMSoftWall)>,
    players: Query<'w, 's, &'static mut BMPlayer>,
    stage: ResMut<'w, BMStage>,
}

pub fn bm_bomb_tick(
    art: Res<StoryArt>,
    mut commands: Commands,
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    field: BlastField,
    font: Res<UiFont>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }

    let BlastField {
        mut warnings,
        mut bombs,
        hard_walls,
        soft_walls,
        mut players,
        mut stage,
    } = field;
    if bombs.is_empty() {
        return;
    }
    let hard = hard_walls.iter().map(|p| (p.col, p.row)).collect();
    let bomb_at: HashMap<_, _> = bombs.iter().map(|(e, _, p)| ((p.col, p.row), e)).collect();
    let stops = soft_walls
        .iter()
        .map(|(_, p, _)| (p.col, p.row))
        .chain(bomb_at.keys().copied())
        .collect();
    let mut paths = HashMap::new();
    let mut pending = BinaryHeap::new();
    let mut chain_bonus = 0;
    let mut danger = HashMap::new();
    for (entity, mut bomb, tp) in &mut bombs {
        // 放置者阵亡后仍能清除遥控炸弹，给旁边玩家完整的撤离时间。
        if bomb.remote && bomb.owner.is_none_or(|owner| !players.contains(owner)) {
            bomb.remote = false;
            bomb.fuse = Timer::from_seconds(BM_BOMB_FUSE, TimerMode::Once);
        }
        bomb.fuse.tick(time.delta());
        let cells = blast_cells((tp.col, tp.row), bomb.range, &hard, &stops);
        let phase = if bomb.triggered || (!bomb.remote && bomb.fuse.just_finished()) {
            Phase::Exploding
        } else if bomb.remote {
            Phase::Remote
        } else if bomb.fuse.remaining_secs() > 0.85 {
            Phase::Counting
        } else {
            Phase::Imminent
        };
        pending.push((phase, entity));
        paths.insert(entity, (phase, cells));
    }

    let mut flame_cells = HashSet::new();
    while let Some((phase, entity)) = pending.pop() {
        let Some((own_phase, path)) = paths.remove(&entity) else {
            continue;
        };
        for cell in path {
            if let Some(next) = bomb_at.get(&cell)
                && paths.contains_key(next)
            {
                pending.push((phase, *next));
            }
            if phase == Phase::Exploding {
                flame_cells.insert(cell);
            } else {
                danger.entry(cell).or_insert(phase);
            }
        }
        if phase != Phase::Exploding {
            continue;
        }
        if own_phase != Phase::Exploding {
            chain_bonus += 100;
        }
        if let Ok((_, bomb, _)) = bombs.get(entity)
            && let Some(owner) = bomb.owner
            && let Ok(mut player) = players.get_mut(owner)
        {
            player.bombs_alive = player.bombs_alive.saturating_sub(1);
        }
        commands.entity(entity).despawn();
    }
    for (pos, mut visibility, mut sprite) in &mut warnings {
        let cell = (pos.col, pos.row);
        let Some(&urgency) = danger.get(&cell).filter(|_| !flame_cells.contains(&cell)) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = Visibility::Inherited;
        sprite.color = match urgency {
            Phase::Remote => Color::srgba(0.16, 0.44, 0.98, 0.85),
            Phase::Counting => Color::srgba(1., 0.42, 0.03, 0.78),
            _ => Color::srgba(
                1.,
                0.08,
                0.05,
                0.8 + 0.2 * (time.elapsed_secs() * 20.).cos(),
            ),
        };
    }
    if flame_cells.is_empty() {
        return;
    }
    sfx.write(PlaySfx(SfxKind::Explosion));
    if chain_bonus > 0 {
        session.score += chain_bonus;
        stage.notify(format!("连锁引爆！奖励 +{chain_bonus}"));
    }
    if stage.hit_lamps(&flame_cells) {
        sfx.write(PlaySfx(SfxKind::Powerup));
    }
    for (entity, pos, wall) in &soft_walls {
        if !flame_cells.contains(&(pos.col, pos.row)) {
            continue;
        }
        commands.entity(entity).despawn();
        match wall.hides {
            HiddenItem::Powerup(kind) => {
                spawn_bm_powerup(&mut commands, &art, pos.col, pos.row, kind, &font)
            }
            HiddenItem::Exit => spawn_bm_exit(&mut commands, &art, pos.col, pos.row),
            HiddenItem::Nothing => {}
        }
    }
    // 火焰
    for (c, r) in flame_cells {
        let pos = tile_center(c, r);
        spawn_bm_flame(&mut commands, &art, pos);
    }
}

pub fn bm_flame_tick(
    mut commands: Commands,
    time: Res<Time>,
    session: Res<GameSession>,
    mut flames: Query<(Entity, &mut BMFlame, &mut Transform)>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    for (entity, mut flame, mut transform) in &mut flames {
        flame.timer.tick(time.delta());
        let t = flame.timer.fraction();
        let envelope = if t < 0.15 { t / 0.15 } else { 1.0 - t * 0.35 };
        let flicker = (t * 32.0).sin() * 0.08;
        let scale = (envelope + flicker).clamp(0.72, 1.08);
        transform.scale = Vec3::new(scale, 1.0 / scale.max(0.8), 1.0);
        if flame.timer.just_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::constants::{BM_COLS, BM_ROWS, P1_SPAWN, P2_SPAWN};
    use super::super::super::geometry::{in_safe_zone, is_border};
    use super::super::super::levels::MISSIONS;
    use super::*;

    #[test]
    fn fire_stops_before_stone_and_on_the_first_brick_or_bomb() {
        let cells = blast_cells(
            (4, 6),
            3,
            &HashSet::from([(4, 5)]),
            &HashSet::from([(3, 6), (6, 6)]),
        );
        assert_eq!(
            cells,
            [(4, 6), (4, 7), (4, 8), (4, 9), (3, 6), (5, 6), (6, 6)]
        );
    }

    fn neighbors((x, y): Cell) -> [Cell; 4] {
        [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)]
    }

    #[test]
    fn every_patrol_has_its_own_open_cell() {
        for mission in &MISSIONS {
            let board: HashMap<_, _> = mission.cells().collect();
            assert_eq!(board.len(), ((BM_COLS - 2) * (BM_ROWS - 2)) as usize);
            assert_eq!(board.values().filter(|&&t| t == b'E').count(), 1);
            let mut count = 0;
            for (&(x, y), &tile) in &board {
                assert!((1..BM_COLS - 1).contains(&x) && (1..BM_ROWS - 1).contains(&y));
                assert!(b"#+.aodkFBR123E".contains(&tile));
                if in_safe_zone(x, y) {
                    assert_eq!(tile, b'.');
                }
                if b"aodk".contains(&tile) {
                    count += 1;
                    assert!(
                        neighbors((x, y))
                            .iter()
                            .any(|p| board.get(p) == Some(&b'.')),
                        "{} ({x},{y})",
                        mission.name
                    );
                    for (sx, sy) in [P1_SPAWN, P2_SPAWN] {
                        assert!((x - sx).abs() + (y - sy).abs() >= 5);
                    }
                }
            }
            assert!(count >= mission.quota);
        }
    }

    #[test]
    fn both_spawns_can_clear_every_room_and_light_all_groups_without_upgrades() {
        for level in 1..=10 {
            let stage = BMStage::new(level);
            let map = stage.mission();
            let mut hard = HashSet::new();
            for x in 0..BM_COLS {
                for y in 0..BM_ROWS {
                    if is_border(x, y) {
                        hard.insert((x, y));
                    }
                }
            }
            hard.extend(map.cells().filter_map(|(p, t)| (t == b'#').then_some(p)));
            for spawn in [P1_SPAWN, P2_SPAWN] {
                let mut bricks: HashSet<_> = map
                    .cells()
                    .filter_map(|(p, t)| b"+FBRE".contains(&t).then_some(p))
                    .collect();
                let mut open = HashSet::from([spawn]);
                // 只在有两步撤离路线的格子放弹。逐轮扩展可达区域，直到无法再炸开新砖。
                let safe = |p, open: &HashSet<Cell>| {
                    neighbors(p).into_iter().any(|q| {
                        open.contains(&q)
                            && neighbors(q).iter().any(|r| *r != p && open.contains(r))
                    })
                };
                loop {
                    let mut stack: Vec<_> = open.iter().copied().collect();
                    while let Some(cell) = stack.pop() {
                        for p in neighbors(cell) {
                            if !hard.contains(&p) && !bricks.contains(&p) && open.insert(p) {
                                stack.push(p);
                            }
                        }
                    }
                    let before = bricks.len();
                    for &p in &open {
                        if safe(p, &open) {
                            for cell in blast_cells(p, 1, &hard, &bricks) {
                                bricks.remove(&cell);
                            }
                        }
                    }
                    if before == bricks.len() {
                        break;
                    }
                }
                assert_eq!(
                    open.len() + hard.len(),
                    (BM_COLS * BM_ROWS) as usize,
                    "level {level}, {spawn:?}"
                );
                for group in &stage.lamps {
                    assert!((1..=2).contains(&group.len()));
                    assert!(
                        open.iter().any(|&origin| safe(origin, &open)
                            && group
                                .iter()
                                .all(|p| blast_cells(origin, 1, &hard, &bricks).contains(p))),
                        "level {level}, {group:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn exit_needs_both_quota_and_ordered_complete_groups() {
        let mut stage = BMStage::new(7);
        assert!(!stage.two_player && stage.p2_lives < 0);
        let first = stage.lamps[0].iter().copied().collect();
        let second = stage.lamps[1].iter().copied().collect();
        assert!(!stage.hit_lamps(&second));
        assert!(stage.hit_lamps(&first));
        assert!(!stage.hit_lamps(&HashSet::from([stage.lamps[1][0]])));
        assert_eq!(stage.lit, 1);
        assert!(stage.hit_lamps(&second));
        assert!(!stage.ready());
        stage.defeated = stage.mission().quota;
        assert!(stage.ready());
    }
}

#[test]
fn chain_warns_the_whole_route_before_detonating_each_bomb_once() {
    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .init_resource::<StoryArt>()
        .init_resource::<Time>()
        .insert_resource(UiFont(default()))
        .insert_resource(BMStage::new(6))
        .insert_resource(GameSession {
            kind: GameKind::BombMaze,
            level: 6,
            score: 0,
            lives: 3,
            paused: false,
            finished: false,
            won: false,
            status: String::new(),
        })
        .add_message::<PlaySfx>()
        .add_systems(Update, bm_bomb_tick);
    let mut p = BMPlayer::new(0);
    p.bombs_alive = 2;
    let owner = app.world_mut().spawn(p).id();
    let bomb = |col, remote| {
        (
            BMTilePos { col, row: 1 },
            BMBomb {
                fuse: Timer::from_seconds(if remote { 60. } else { 0.6 }, TimerMode::Once),
                range: 1,
                owner: Some(owner),
                remote,
                triggered: false,
            },
        )
    };
    let first = app.world_mut().spawn(bomb(3, false)).id();
    let second = app.world_mut().spawn(bomb(4, true)).id();
    let ring = app
        .world_mut()
        .spawn((
            BMTilePos { col: 5, row: 1 },
            BlastWarning,
            Visibility::Hidden,
            Sprite::default(),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(ring),
        Some(&Visibility::Inherited)
    );
    let warning = app.world().get::<Sprite>(ring).unwrap().color.to_srgba();
    assert!(
        warning.red > 0.9 && warning.green < 0.2,
        "遥控弹会被提前引爆，末端也要变红"
    );
    app.world_mut().get_mut::<BMBomb>(first).unwrap().triggered = true;
    app.update();
    for e in [first, second] {
        assert!(app.world().get::<BMBomb>(e).is_none());
    }
    assert_eq!(app.world().get::<BMPlayer>(owner).unwrap().bombs_alive, 0);
    assert_eq!(
        app.world().get::<Visibility>(ring),
        Some(&Visibility::Hidden)
    );
    assert!(app.world().resource::<BMStage>().ready());
    assert_eq!(app.world().resource::<GameSession>().score, 100);
}
