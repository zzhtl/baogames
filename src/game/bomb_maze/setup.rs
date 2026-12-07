use bevy::prelude::*;
use rand::prelude::*;
use std::time::Duration;

use crate::common::render::{UiFont, text};
use crate::game::hud::hud_text_anchored;
use crate::game::model::{Collider, GameEntity, GameKind};
use crate::game::storybook::{self, Arcade, StoryArt, TileArt};
use bevy::sprite::Anchor;

use super::components::*;
use super::constants::*;
use super::geometry::{in_safe_zone, is_border, is_pillar, tile_center};
use super::resources::{BMControls, BMStage};

// ========== 关卡建图 ==========
pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
) {
    commands.insert_resource(BMControls::default());
    paint_field(commands, art);

    let mut rng = thread_rng();
    let soft_cells = generate_soft_cells(&mut rng);
    let hidden_map = decide_hidden_items(&soft_cells, level);

    // 生成硬墙
    for c in 0..BM_COLS {
        for r in 0..BM_ROWS {
            if is_border(c, r) || is_pillar(c, r) {
                spawn_hard_wall(commands, art, c, r);
            }
        }
    }
    // 生成软砖
    for (c, r) in &soft_cells {
        let hides = hidden_map
            .get(&(*c, *r))
            .copied()
            .unwrap_or(HiddenItem::Nothing);
        spawn_soft_wall(commands, art, *c, *r, hides);
    }

    // 玩家
    spawn_bm_player(commands, art, 0, P1_SPAWN);
    spawn_bm_player(commands, art, 1, P2_SPAWN);

    // 敌人：等级越高越多种
    let enemies = pick_enemies_for_level(level);
    let mut spawn_cells = enemy_spawn_cells();
    spawn_cells.shuffle(&mut rng);
    for (i, kind) in enemies.iter().enumerate() {
        let (c, r) = spawn_cells[i % spawn_cells.len()];
        spawn_bm_enemy(commands, art, c, r, *kind);
    }

    spawn_hud(commands, font, art, hud_root, level);

    commands.insert_resource(BMStage {
        level,
        time_left: 200.0,
        p1_lives: 3,
        p2_lives: 3,
        p1_respawn: 0.0,
        p2_respawn: 0.0,
        all_enemies_dead_msg_shown: false,
        status: "炸开软砖，找到出口逃出迷宫！".to_string(),
    });
}

fn generate_soft_cells(rng: &mut impl Rng) -> Vec<(i32, i32)> {
    let mut soft_cells: Vec<(i32, i32)> = Vec::new();
    for c in 1..BM_COLS - 1 {
        for r in 1..BM_ROWS - 1 {
            if is_border(c, r) || is_pillar(c, r) || in_safe_zone(c, r) {
                continue;
            }
            if rng.r#gen::<f32>() < SOFT_WALL_DENSITY {
                soft_cells.push((c, r));
            }
        }
    }
    soft_cells.shuffle(rng);
    soft_cells
}

fn decide_hidden_items(
    soft_cells: &[(i32, i32)],
    level: u8,
) -> std::collections::HashMap<(i32, i32), HiddenItem> {
    let mut map = std::collections::HashMap::new();
    let exit_idx = if !soft_cells.is_empty() {
        Some(0_usize)
    } else {
        None
    };
    let powerup_count = (3 + (level / 2) as usize).min(soft_cells.len().saturating_sub(1));
    let powerup_kinds = pick_powerup_kinds(level, powerup_count);

    if let Some(idx) = exit_idx {
        map.insert(soft_cells[idx], HiddenItem::Exit);
    }
    for (i, kind) in powerup_kinds.iter().enumerate() {
        let cell = soft_cells[exit_idx.map(|e| e + 1 + i).unwrap_or(i)];
        map.insert(cell, HiddenItem::Powerup(*kind));
    }
    map
}

fn pick_powerup_kinds(level: u8, count: usize) -> Vec<PowerupKind> {
    let mut pool = vec![
        PowerupKind::Fire,
        PowerupKind::Fire,
        PowerupKind::Bomb,
        PowerupKind::Bomb,
        PowerupKind::Speed,
    ];
    if level >= 2 {
        pool.push(PowerupKind::BombPass);
    }
    if level >= 3 {
        pool.push(PowerupKind::Detonator);
    }
    let mut rng = thread_rng();
    pool.shuffle(&mut rng);
    pool.truncate(count);
    pool
}

fn pick_enemies_for_level(level: u8) -> Vec<EnemyKind> {
    let lvl = level.max(1) as usize;
    let mut list = Vec::new();
    let balloom = (3 + lvl).min(7);
    for _ in 0..balloom {
        list.push(EnemyKind::Balloom);
    }
    if level >= 2 {
        for _ in 0..(1 + lvl / 2).min(4) {
            list.push(EnemyKind::Oneal);
        }
    }
    if level >= 4 {
        for _ in 0..((lvl / 3).min(3)) {
            list.push(EnemyKind::Doll);
        }
    }
    if level >= 6 {
        for _ in 0..((lvl / 4).min(2)) {
            list.push(EnemyKind::Kondoria);
        }
    }
    list
}

fn enemy_spawn_cells() -> Vec<(i32, i32)> {
    let mut cells = Vec::new();
    let candidates = [
        (13, 1),
        (13, 9),
        (13, 5),
        (7, 5),
        (9, 1),
        (9, 9),
        (5, 5),
        (11, 3),
        (11, 7),
    ];
    for (c, r) in candidates {
        if !is_border(c, r) && !is_pillar(c, r) {
            cells.push((c, r));
        }
    }
    cells
}

// ========== 绘制 / 实体生成 ==========
fn paint_field(commands: &mut Commands, art: &StoryArt) {
    art.plaque(
        commands,
        Vec2::new(BM_OFFSET_X, BM_OFFSET_Y),
        Vec2::new(BM_PLAY_W, BM_PLAY_H) + Vec2::splat(8.0),
        storybook::PINE,
        storybook::EDGE,
        Z_FLOOR - 0.4,
    );
    for row in 0..BM_ROWS {
        for col in 0..BM_COLS {
            let mut tile = StoryArt::picture(&art.floor, Vec2::splat(BM_TILE));
            tile.color = if (col + row) % 2 == 0 {
                Color::srgb(0.86, 0.96, 0.87)
            } else {
                Color::srgb(0.82, 0.94, 0.85)
            };
            commands.spawn((
                tile,
                Transform::from_translation(tile_center(col, row).extend(Z_GRID)),
                GameEntity,
            ));
        }
    }
}
fn spawn_hard_wall(commands: &mut Commands, art: &StoryArt, col: i32, row: i32) {
    let mut tile = art.tile(TileArt::Stone, BM_TILE + 0.5);
    tile.flip_x = (col + row) % 3 == 0;
    commands.spawn((
        tile,
        Transform::from_translation(tile_center(col, row).extend(Z_TILE)),
        BMHardWall,
        BMTilePos { col, row },
        GameEntity,
    ));
}
fn spawn_soft_wall(commands: &mut Commands, art: &StoryArt, col: i32, row: i32, hides: HiddenItem) {
    let mut tile = art.tile(TileArt::Brick, BM_TILE - 0.6);
    tile.flip_x = (col + row) % 2 == 0;
    commands.spawn((
        tile,
        Transform::from_translation(tile_center(col, row).extend(Z_TILE)),
        BMSoftWall { hides },
        BMTilePos { col, row },
        Collider {
            size: Vec2::splat(BM_TILE - 2.0),
        },
        GameEntity,
    ));
}
pub fn spawn_bm_player(commands: &mut Commands, art: &StoryArt, id: usize, spawn: (i32, i32)) {
    let form = if id == 0 { Arcade::Blue } else { Arcade::Red };
    commands.spawn((
        art.arcade(form, BM_PLAYER_SIZE + 5.0),
        Transform::from_translation(tile_center(spawn.0, spawn.1).extend(Z_ACTOR)),
        BMPlayer::new(id),
        Collider {
            size: Vec2::splat(BM_PLAYER_SIZE - 4.0),
        },
        GameEntity,
    ));
}
fn spawn_bm_enemy(commands: &mut Commands, art: &StoryArt, col: i32, row: i32, kind: EnemyKind) {
    let form = match kind {
        EnemyKind::Balloom => Arcade::Balloon,
        EnemyKind::Oneal => Arcade::Orange,
        EnemyKind::Doll => Arcade::Doll,
        EnemyKind::Kondoria => Arcade::Bat,
    };
    let mut rng = thread_rng();
    let dir = *Dir4::all().choose(&mut rng).expect("四向移动含有方向");
    commands.spawn((
        art.arcade(form, BM_ENEMY_SIZE + 3.0),
        Transform::from_translation(tile_center(col, row).extend(Z_ACTOR - 0.05)),
        BMEnemy {
            kind,
            dir,
            change_timer: rng.gen_range(0.8..2.4),
        },
        Collider {
            size: Vec2::splat(BM_ENEMY_SIZE - 4.0),
        },
        GameEntity,
    ));
}

pub fn spawn_bm_bomb(
    commands: &mut Commands,
    art: &StoryArt,
    col: i32,
    row: i32,
    range: i32,
    owner: Option<Entity>,
    remote: bool,
) -> Entity {
    let pos = tile_center(col, row);
    commands
        .spawn((
            art.arcade(Arcade::Bomb, BM_BOMB_SIZE),
            Transform::from_translation(pos.extend(Z_BOMB)),
            BMBomb {
                fuse: Timer::new(
                    Duration::from_millis(if remote {
                        60_000
                    } else {
                        (BM_BOMB_FUSE * 1000.0) as u64
                    }),
                    TimerMode::Once,
                ),
                range,
                owner,
                remote,
                triggered: false,
            },
            BMTilePos { col, row },
            Collider {
                size: Vec2::splat(BM_BOMB_SIZE - 4.0),
            },
            GameEntity,
        ))
        .id()
}

pub fn spawn_bm_flame(commands: &mut Commands, art: &StoryArt, pos: Vec2) {
    commands.spawn((
        art.arcade(Arcade::Burst, BM_FLAME_SIZE),
        Transform::from_translation(pos.extend(Z_FLAME)),
        BMFlame {
            timer: Timer::new(Duration::from_secs_f32(BM_FLAME_LIFE), TimerMode::Once),
        },
        Collider {
            size: Vec2::splat(BM_FLAME_SIZE - 6.0),
        },
        GameEntity,
    ));
}

pub fn spawn_bm_powerup(
    commands: &mut Commands,
    art: &StoryArt,
    col: i32,
    row: i32,
    kind: PowerupKind,
    font: &UiFont,
) {
    let pos = tile_center(col, row);
    let bg = kind.color();
    let parent = commands
        .spawn((
            art.rounded(Vec2::splat(BM_TILE - 8.0), bg),
            Transform::from_translation(pos.extend(Z_ITEM)),
            BMPowerup { kind },
            BMTilePos { col, row },
            Collider {
                size: Vec2::splat(BM_TILE - 8.0),
            },
            GameEntity,
        ))
        .id();
    // 内框
    commands
        .spawn((
            art.rounded(Vec2::splat(BM_TILE - 14.0), storybook::INK),
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.05)),
            GameEntity,
        ))
        .insert(ChildOf(parent));
    // 标签字
    text(
        commands,
        font,
        kind.label(),
        Vec2::ZERO,
        16.0,
        bg,
        GameEntity,
    )
    .insert(Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)))
    .insert(ChildOf(parent));
}

pub fn spawn_bm_exit(commands: &mut Commands, art: &StoryArt, col: i32, row: i32) {
    commands.spawn((
        art.tile(TileArt::ClosedGate, BM_TILE - 2.0),
        Transform::from_translation(tile_center(col, row).extend(Z_ITEM)),
        BMExit,
        BMTilePos { col, row },
        Collider {
            size: Vec2::splat(BM_TILE - 8.0),
        },
        GameEntity,
    ));
}

fn spawn_hud(commands: &mut Commands, font: &UiFont, art: &StoryArt, root: Entity, level: u8) {
    art.map_hud(
        commands,
        font,
        root,
        GameKind::BombMaze,
        (BMHud::Time, BMHud::Score, BMHud::Status),
    );
    let x = 268.0;
    for y in [133.0, 4.0, -127.0] {
        let card = art.plaque(
            commands,
            Vec2::new(x, y),
            Vec2::new(145.0, 114.0),
            storybook::CREAM,
            storybook::EDGE,
            0.0,
        );
        commands.entity(card).insert(ChildOf(root));
    }
    hud_text_anchored(
        commands,
        font,
        root,
        &format!("第 {level} 关"),
        Vec2::new(x, 154.0),
        23.0,
        storybook::INK,
        Anchor::CENTER,
        BMHud::Stage,
    );
    hud_text_anchored(
        commands,
        font,
        root,
        "",
        Vec2::new(x, 110.0),
        17.0,
        storybook::PINE,
        Anchor::CENTER,
        BMHud::Enemies,
    );
    for (i, (name, icon, lives, power)) in [
        ("P1", Arcade::Blue, BMHud::P1Lives, BMHud::P1Power),
        ("P2", Arcade::Red, BMHud::P2Lives, BMHud::P2Power),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 4.0 - i as f32 * 131.0;
        commands.spawn((
            art.arcade(icon, 42.0),
            Transform::from_xyz(x - 42.0, y + 21.0, 0.5),
            ChildOf(root),
            GameEntity,
        ));
        hud_text_anchored(
            commands,
            font,
            root,
            name,
            Vec2::new(x - 14.0, y + 28.0),
            15.0,
            storybook::MUTED,
            Anchor::CENTER_LEFT,
            (),
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(x - 14.0, y + 6.0),
            17.0,
            storybook::INK,
            Anchor::CENTER_LEFT,
            lives,
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(x, y - 30.0),
            15.5,
            storybook::PINE,
            Anchor::CENTER,
            power,
        );
    }
}
