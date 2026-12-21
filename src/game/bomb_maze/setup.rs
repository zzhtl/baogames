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
use super::geometry::{is_border, tile_center};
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
    let stage = BMStage::new(level);
    let mission = stage.mission();
    for c in 0..BM_COLS {
        for r in 0..BM_ROWS {
            if is_border(c, r) {
                spawn_hard_wall(commands, art, c, r);
            }
        }
    }
    let mut bonus = [
        PowerupKind::Fire,
        PowerupKind::Bomb,
        PowerupKind::Speed,
        PowerupKind::BombPass,
    ];
    bonus.shuffle(&mut rng);
    let rewards = mission
        .cells()
        .filter_map(|(pos, tile)| (tile == b'+').then_some(pos))
        .choose_multiple(&mut rng, bonus.len());
    for ((c, r), tile) in mission.cells() {
        match tile {
            b'#' => {
                spawn_hard_wall(commands, art, c, r);
                continue;
            }
            b'a' => spawn_bm_enemy(commands, art, c, r, EnemyKind::Balloom),
            b'o' => spawn_bm_enemy(commands, art, c, r, EnemyKind::Oneal),
            b'd' => spawn_bm_enemy(commands, art, c, r, EnemyKind::Doll),
            b'k' => spawn_bm_enemy(commands, art, c, r, EnemyKind::Kondoria),
            b'1'..=b'3' => spawn_lamp(
                commands,
                art,
                font,
                tile_center(c, r),
                (tile - b'0') as usize,
            ),
            b'.' => {}
            _ => {
                let item = match tile {
                    b'E' => HiddenItem::Exit,
                    b'F' => HiddenItem::Powerup(PowerupKind::Fire),
                    b'B' => HiddenItem::Powerup(PowerupKind::Bomb),
                    b'R' => HiddenItem::Powerup(PowerupKind::Detonator),
                    _ => rewards
                        .iter()
                        .position(|&cell| cell == (c, r))
                        .map(|i| HiddenItem::Powerup(bonus[i]))
                        .unwrap_or(HiddenItem::Nothing),
                };
                spawn_soft_wall(commands, art, c, r, item);
            }
        }
        commands.spawn((
            art.collection
                .form(4, Vec2::splat(BM_TILE), storybook::HONEY),
            Transform::from_translation(tile_center(c, r).extend(Z_TILE + 0.25)),
            Visibility::Hidden,
            BlastWarning,
            BMTilePos { col: c, row: r },
            GameEntity,
        ));
    }
    spawn_bm_player(commands, art, 0, P1_SPAWN);
    spawn_hud(commands, font, art, hud_root);
    commands.insert_resource(stage);
}

fn spawn_lamp(commands: &mut Commands, art: &StoryArt, font: &UiFont, pos: Vec2, number: usize) {
    let lamp = commands
        .spawn((
            art.collection.form(6, Vec2::splat(34.), storybook::HONEY),
            Transform::from_translation(pos.extend(Z_ITEM)),
            GameEntity,
            Lamp(number),
        ))
        .id();
    commands.spawn((
        art.collection.form(6, Vec2::splat(37.), storybook::INK),
        Transform::from_xyz(0., 0., -0.05),
        ChildOf(lamp),
        GameEntity,
    ));
    text(
        commands,
        font,
        &number.to_string(),
        Vec2::ZERO,
        19.,
        storybook::INK,
        GameEntity,
    )
    .insert((ChildOf(lamp), Transform::from_xyz(0., 0., 0.1)));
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
    let wall = commands
        .spawn((
            tile,
            Transform::from_translation(tile_center(col, row).extend(Z_TILE)),
            BMSoftWall { hides },
            BMTilePos { col, row },
            Collider {
                size: Vec2::splat(BM_TILE - 2.0),
            },
            GameEntity,
        ))
        .id();
    let icon = match hides {
        HiddenItem::Exit => art.tile(TileArt::ClosedGate, 28.),
        HiddenItem::Powerup(_) => art.tile(TileArt::Parcel, 19.),
        HiddenItem::Nothing => return,
    };
    commands.spawn((
        icon,
        Transform::from_xyz(0., 0., 0.1),
        ChildOf(wall),
        GameEntity,
    ));
}
pub fn spawn_bm_player(commands: &mut Commands, art: &StoryArt, id: usize, spawn: (i32, i32)) {
    let form = if id == 0 { Arcade::Blue } else { Arcade::Red };
    commands.spawn((
        art.arcade(form, BM_PLAYER_SIZE + 10.0),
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
        art.arcade(form, BM_ENEMY_SIZE + 8.0),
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
            BMPowerup { kind, fresh: true },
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

fn spawn_hud(commands: &mut Commands, font: &UiFont, art: &StoryArt, root: Entity) {
    let remote = crate::game::pointer::button(
        commands,
        art,
        font,
        root,
        Vec2::new(65.0, 234.0),
        98.0,
        "遥控引爆",
        crate::common::settings::InputAction::Secondary,
    );
    commands
        .entity(remote)
        .insert((RemoteButton, Visibility::Hidden));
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
    let join = crate::game::pointer::button(
        commands,
        art,
        font,
        root,
        Vec2::new(x, -154.),
        108.,
        "伙伴加入",
        crate::common::settings::InputAction::Primary,
    );
    commands.entity(join).insert(JoinButton);
    hud_text_anchored(
        commands,
        font,
        root,
        "",
        Vec2::new(x, 131.),
        16.,
        storybook::PINE,
        Anchor::CENTER,
        BMHud::Lamps,
    );
    hud_text_anchored(
        commands,
        font,
        root,
        "",
        Vec2::new(x, 164.0),
        16.0,
        storybook::INK,
        Anchor::CENTER,
        BMHud::Stage,
    );
    hud_text_anchored(
        commands,
        font,
        root,
        "",
        Vec2::new(x, 99.0),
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
            BMHud::Mode(i),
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
