use bevy::prelude::*;
use rand::prelude::*;
use std::time::Duration;

use crate::common::render::{UiFont, attach_sprite_parts, text};
use crate::common::settings::{InputAction, PlayerBindings};
use crate::game::hud::{hud_text, hud_text_anchored};
use crate::game::model::{Collider, GameEntity, GameKind, Lifetime, Velocity};
use crate::game::storybook::{self, StoryArt, TileArt, collection::CollectionArt};
use bevy::sprite::Anchor;

use super::components::*;
use super::constants::*;
use super::geometry::{subtile_center, tile_center};
use super::palette::COLOR_BASE;
use super::resources::{TankControls, TankStage};
use super::sprites::{
    BASE_EAGLE, ICE_TILE, PU_CLOCK, PU_GRENADE, PU_HELMET, PU_SHOVEL, PU_STAR, PU_TANK, STEEL_TILE,
    WATER_TILE,
};

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    bindings: &PlayerBindings,
) {
    commands.insert_resource(TankControls::default());
    spawn_play_field(commands, art);
    spawn_map(commands, art, level);
    spawn_hud(commands, font, art, hud_root, level);
    spawn_mode_select_ui(commands, font, art, bindings);
    art.arcade_controls(commands, font, hud_root, bindings, "按住左键移动并开火");

    commands.insert_resource(TankStage {
        remaining_to_spawn: STAGE_TOTAL_ENEMIES,
        spawn_timer: 1.5,
        spawn_idx: 0,
        stage_num: level,
        p1_lives: 2,
        p2_lives: 2,
        p1_respawn: 0.0,
        p2_respawn: 0.0,
        base_alive: true,
        kills: 0,
        two_player: false,
        mode_selected: false,
        freeze_timer: 0.0,
    });
}

const MODES: [(InputAction, f32, &str); 2] = [
    (InputAction::Primary, -36.0, "单人出发"),
    (InputAction::Secondary, -77.0, "双人合作"),
];
const MODE_SIZE: Vec2 = Vec2::new(218.0, 33.0);

pub(super) fn mode_at(pos: Vec2) -> Option<InputAction> {
    MODES.into_iter().find_map(|(action, y, _)| {
        let center = Vec2::new(PLAY_OFFSET_X, PLAY_OFFSET_Y + y);
        Rect::from_center_size(center, MODE_SIZE)
            .contains(pos)
            .then_some(action)
    })
}

fn spawn_mode_select_ui(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    bindings: &PlayerBindings,
) {
    let center = Vec2::new(PLAY_OFFSET_X, PLAY_OFFSET_Y);
    commands.spawn((
        art.rounded(Vec2::splat(PLAY_SIZE), Color::srgba(0.06, 0.16, 0.15, 0.72)),
        Transform::from_translation(center.extend(5.0)),
        ModeSelectUi,
        GameEntity,
    ));
    commands.spawn((
        art.rounded(Vec2::new(320.0, 235.0), storybook::CREAM),
        Transform::from_translation(center.extend(5.2)),
        ModeSelectUi,
        GameEntity,
    ));
    if let Some(icon) = art.cover(GameKind::Tank, 82.0) {
        commands.spawn((
            icon,
            Transform::from_translation((center + Vec2::Y * 62.0).extend(6.0)),
            ModeSelectUi,
            GameEntity,
        ));
    }
    text(
        commands,
        font,
        "选择模式",
        center + Vec2::Y * 5.0,
        25.0,
        storybook::INK,
        ModeSelectUi,
    )
    .insert(GameEntity);
    for (action, y, label) in MODES {
        let pos = center + Vec2::Y * y;
        commands.spawn((
            art.rounded(MODE_SIZE, storybook::PINE),
            Transform::from_translation(pos.extend(5.5)),
            ModeSelectUi,
            GameEntity,
        ));
        text(
            commands,
            font,
            &format!("{}   {label}", bindings.binding(action).keyboard.label()),
            pos,
            18.0,
            storybook::CREAM,
            ModeSelectUi,
        )
        .insert(GameEntity);
    }
}

pub fn spawn_initial_players_for_mode(commands: &mut Commands, two_player: bool) {
    let p1_pos = tile_center(PLAYER1_SPAWN.0, PLAYER1_SPAWN.1);
    spawn_player_tank(commands, 0, p1_pos);
    if two_player {
        let p2_pos = tile_center(PLAYER2_SPAWN.0, PLAYER2_SPAWN.1);
        spawn_player_tank(commands, 1, p2_pos);
    }
}

fn spawn_play_field(commands: &mut Commands, art: &StoryArt) {
    let center = Vec2::new(PLAY_OFFSET_X, PLAY_OFFSET_Y);
    art.plaque(
        commands,
        center,
        Vec2::splat(PLAY_SIZE + 10.0),
        Color::srgb(0.24, 0.36, 0.26),
        storybook::EDGE,
        -1.4,
    );
    for row in 0..MAP_TILES_PER_SIDE {
        for col in 0..MAP_TILES_PER_SIDE {
            let mut field = StoryArt::picture(&art.floor, Vec2::splat(TILE));
            field.color = if (row + col) % 2 == 0 {
                Color::srgb(0.78, 0.87, 0.75)
            } else {
                Color::srgb(0.73, 0.84, 0.70)
            };
            commands.spawn((
                field,
                Transform::from_translation(tile_center(col, row).extend(-0.6)),
                GameEntity,
            ));
        }
    }
}

fn spawn_map(commands: &mut Commands, art: &StoryArt, level: u8) {
    let map = &STAGE_MAPS[usize::from(level).clamp(1, STAGE_MAPS.len()) - 1];
    for (row, line) in map.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let row = row as i32;
            let col = col as i32;
            match ch {
                'b' => spawn_brick_tile(commands, art, col, row),
                's' => spawn_steel(commands, col, row),
                'w' => spawn_water(commands, col, row),
                'g' => spawn_bush(commands, art, col, row),
                'i' => spawn_ice(commands, col, row),
                'E' => spawn_base(commands, col, row),
                _ => {}
            }
        }
    }
}

fn spawn_hud(commands: &mut Commands, font: &UiFont, art: &StoryArt, root: Entity, level: u8) {
    art.arcade_panel(commands, font, root, GameKind::Tank);
    for (i, (name, value, kind)) in [
        ("关卡", level.to_string(), TankHudKind::Stage),
        ("还有对手", "20".into(), TankHudKind::Enemies),
        ("P1 爱心", "×2".into(), TankHudKind::P1Lives),
        ("P2 爱心", "×2".into(), TankHudKind::P2Lives),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 150.0 - i as f32 * 38.0;
        let label = hud_text_anchored(
            commands,
            font,
            root,
            name,
            Vec2::new(145.0, y),
            18.0,
            storybook::MUTED,
            Anchor::CENTER_LEFT,
            (),
        );
        let number = hud_text_anchored(
            commands,
            font,
            root,
            &value,
            Vec2::new(325.0, y),
            22.0,
            storybook::INK,
            Anchor::CENTER_RIGHT,
            TankHud { kind },
        );
        if i == 3 {
            commands.entity(label).insert(P2Hud);
            commands.entity(number).insert(P2Hud);
        }
    }
    hud_text(
        commands,
        font,
        root,
        "基地安全",
        Vec2::new(236.0, -25.0),
        20.0,
        storybook::PINE,
        TankHud {
            kind: TankHudKind::Base,
        },
    );
    hud_text(
        commands,
        font,
        root,
        "",
        Vec2::new(236.0, -62.0),
        16.0,
        storybook::MUTED,
        TankHud {
            kind: TankHudKind::Freeze,
        },
    );
}

// ========== 地形 ==========
fn spawn_brick_tile(commands: &mut Commands, art: &StoryArt, col: i32, row: i32) {
    // 一个全块拆成 2x2 个子格
    let sx0 = col * 2;
    let sy0 = row * 2;
    for dy in 0..2 {
        for dx in 0..2 {
            let pos = subtile_center(sx0 + dx, sy0 + dy);
            commands.spawn((
                art.tile(TileArt::Brick, SUBTILE + 0.4),
                Transform::from_translation(pos.extend(Z_TILE)),
                BrickFC,
                Collider {
                    size: Vec2::splat(SUBTILE),
                },
                GameEntity,
            ));
        }
    }
}

fn spawn_steel(commands: &mut Commands, col: i32, row: i32) {
    let pos = tile_center(col, row);
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(32.0)),
            Transform::from_translation(pos.extend(Z_TILE)),
            SteelFC,
            Collider {
                size: Vec2::splat(32.0),
            },
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, &STEEL_TILE, GameEntity);
}

fn spawn_water(commands: &mut Commands, col: i32, row: i32) {
    let pos = tile_center(col, row);
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(32.0)),
            Transform::from_translation(pos.extend(Z_TILE)),
            WaterFC,
            Collider {
                size: Vec2::splat(32.0),
            },
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, &WATER_TILE, GameEntity);
}

fn spawn_bush(commands: &mut Commands, art: &StoryArt, col: i32, row: i32) {
    commands.spawn((
        art.tile(TileArt::Hedge, TILE),
        Transform::from_translation(tile_center(col, row).extend(Z_BUSH)),
        BushFC,
        GameEntity,
    ));
}

fn spawn_ice(commands: &mut Commands, col: i32, row: i32) {
    let pos = tile_center(col, row);
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(32.0)),
            Transform::from_translation(pos.extend(Z_TILE - 0.1)),
            IceFC,
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, &ICE_TILE, GameEntity);
}

fn spawn_base(commands: &mut Commands, col: i32, row: i32) {
    let pos = tile_center(col, row);
    // 底座 + 鹰徽（子块随 base despawn 一起清理）
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(28.0)),
            Transform::from_translation(pos.extend(Z_BASE)),
            BaseFC,
            Collider {
                size: Vec2::splat(28.0),
            },
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, &BASE_EAGLE, GameEntity);
}

pub fn spawn_destroyed_base(commands: &mut Commands, pos: Vec2) {
    let parent = commands
        .spawn((
            Sprite::from_color(COLOR_BASE, Vec2::splat(28.0)),
            Transform::from_translation(pos.extend(Z_BASE)),
            GameEntity,
        ))
        .id();
    for rotation in [0.78_f32, -0.78] {
        commands
            .spawn((
                Sprite::from_color(Color::srgb(0.78, 0.20, 0.12), Vec2::new(24.0, 5.0)),
                Transform::from_translation(Vec3::new(0.0, 0.0, 0.12))
                    .with_rotation(Quat::from_rotation_z(rotation)),
                GameEntity,
            ))
            .insert(ChildOf(parent));
    }
}

// ========== 坦克与特效 ==========

pub fn spawn_player_tank(commands: &mut Commands, id: usize, pos: Vec2) {
    let frame = usize::from(id != 0);
    let parent = commands
        .spawn((
            CollectionArt::vehicle(frame, Vec2::splat(TANK_SIZE + 1.0)),
            Transform::from_translation(pos.extend(Z_TANK)),
            GameEntity,
            TankFC {
                side: TankSide::Player,
                speed: PLAYER_SPEED,
                fire_cd: PLAYER_FIRE_CD,
                fire_cd_left: 0.0,
                bullet_speed: PLAYER_BULLET_SPEED,
                max_bullets: 1,
                bullets_alive: 0,
                hp: 1,
                shield_left: SPAWN_SHIELD_TIME,
                coast_left: 0.0,
                hit_t: 0.0,
                motion_t: 0.0,
                moving: false,
            },
            TankDir::Up,
            PlayerTankFC { id },
            Collider {
                size: Vec2::splat(TANK_SIZE - 2.0),
            },
        ))
        .id();
    spawn_shield_visual(commands, parent);
}

pub fn spawn_enemy_tank(commands: &mut Commands, pos: Vec2, kind: EnemyTankKind) {
    // 按兵种配精灵 + (速度, 子弹速度, 血量)
    let (frame, speed, bullet_speed, hp) = match kind {
        EnemyTankKind::Basic => (2, ENEMY_SPEED_BASE, ENEMY_BULLET_SPEED, 1),
        EnemyTankKind::Fast => (3, ENEMY_SPEED_BASE * 1.8, ENEMY_BULLET_SPEED, 1),
        EnemyTankKind::Power => (4, ENEMY_SPEED_BASE, ENEMY_BULLET_SPEED * 1.6, 1),
        EnemyTankKind::Armor => (5, ENEMY_SPEED_BASE * 0.85, ENEMY_BULLET_SPEED, 3),
    };
    commands.spawn((
        CollectionArt::vehicle(frame, Vec2::splat(TANK_SIZE + 1.0)),
        Transform {
            translation: pos.extend(Z_TANK),
            rotation: Quat::from_rotation_z(TankDir::Down.rotation()),
            ..default()
        },
        GameEntity,
        TankFC {
            side: TankSide::Enemy,
            speed,
            fire_cd: ENEMY_FIRE_CD,
            fire_cd_left: rand::thread_rng().gen_range(0.4..1.2),
            bullet_speed,
            max_bullets: 1,
            bullets_alive: 0,
            hp,
            shield_left: 0.0,
            coast_left: 0.0,
            hit_t: 0.0,
            motion_t: 0.0,
            moving: false,
        },
        TankDir::Down,
        EnemyTankFC {
            turn_timer: 0.0,
            kind,
        },
        Collider {
            size: Vec2::splat(TANK_SIZE - 2.0),
        },
    ));
}

fn spawn_shield_visual(commands: &mut Commands, owner: Entity) {
    for (offset, size) in [
        (Vec2::new(0.0, 17.0), Vec2::new(30.0, 2.0)),
        (Vec2::new(0.0, -17.0), Vec2::new(30.0, 2.0)),
        (Vec2::new(17.0, 0.0), Vec2::new(2.0, 30.0)),
        (Vec2::new(-17.0, 0.0), Vec2::new(2.0, 30.0)),
    ] {
        commands
            .spawn((
                Sprite::from_color(Color::srgba(0.42, 0.82, 1.0, 0.75), size),
                Transform::from_translation(offset.extend(0.22)),
                TankShieldVisual { owner },
                GameEntity,
            ))
            .insert(ChildOf(owner));
    }
}

pub fn spawn_spawn_effect(
    commands: &mut Commands,
    pos: Vec2,
    side: TankSide,
    player_id: Option<usize>,
    enemy_kind: Option<EnemyTankKind>,
) {
    commands.spawn((
        Sprite::from_color(Color::srgb(0.9, 0.95, 1.0), Vec2::splat(TANK_SIZE)),
        Transform::from_translation(pos.extend(Z_TANK + 0.5)),
        SpawnEffect {
            timer: Timer::new(Duration::from_millis(900), TimerMode::Once),
            spawn_pos: pos,
            side,
            player_id,
            enemy_kind,
        },
        GameEntity,
    ));
}

pub fn spawn_explosion(commands: &mut Commands, pos: Vec2, big: bool) {
    let size = if big { 36.0 } else { 18.0 };
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.78, 0.22), Vec2::splat(size)),
        Transform::from_translation(pos.extend(Z_BULLET + 0.1)),
        Lifetime(Timer::new(Duration::from_millis(220), TimerMode::Once)),
        GameEntity,
    ));
}

pub fn spawn_bullet(
    commands: &mut Commands,
    pos: Vec2,
    dir: TankDir,
    speed: f32,
    side: TankSide,
    power: u8,
    owner: Entity,
) {
    let (edge, core, size) = match side {
        TankSide::Player => (
            Color::srgb(0.02, 0.34, 0.45),
            Color::srgb(0.48, 1.0, 1.0),
            Vec2::new(8.0, 13.0),
        ),
        TankSide::Enemy => (
            Color::srgb(0.80, 0.12, 0.06),
            Color::srgb(1.0, 0.86, 0.30),
            Vec2::splat(10.0),
        ),
    };
    let bullet = commands
        .spawn((
            Sprite::from_color(edge, size),
            Transform::from_translation(pos.extend(Z_BULLET))
                .with_rotation(Quat::from_rotation_z(dir.rotation())),
            BulletFC {
                side,
                dir,
                power,
                owner: Some(owner),
            },
            Velocity(dir.vec() * speed),
            GameEntity,
        ))
        .id();
    commands.spawn((
        Sprite::from_color(core, size - Vec2::splat(4.0)),
        Transform::from_xyz(0.0, 0.0, 0.05),
        ChildOf(bullet),
    ));
}

pub fn spawn_muzzle_flash(commands: &mut Commands, pos: Vec2, dir: TankDir) {
    // 一个短促的发光块，方便玩家看见自己刚开了一炮
    let size = match dir {
        TankDir::Up | TankDir::Down => Vec2::new(14.0, 10.0),
        TankDir::Left | TankDir::Right => Vec2::new(10.0, 14.0),
    };
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.95, 0.6), size),
        Transform::from_translation(pos.extend(Z_BULLET + 0.05)),
        Lifetime(Timer::new(Duration::from_millis(80), TimerMode::Once)),
        GameEntity,
    ));
}

pub fn spawn_powerup(commands: &mut Commands, pos: Vec2, kind: PowerUpKind) {
    let def = match kind {
        PowerUpKind::Star => &PU_STAR,
        PowerUpKind::Grenade => &PU_GRENADE,
        PowerUpKind::Helmet => &PU_HELMET,
        PowerUpKind::Tank => &PU_TANK,
        PowerUpKind::Clock => &PU_CLOCK,
        PowerUpKind::Shovel => &PU_SHOVEL,
    };
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(POWERUP_SIZE)),
            Transform::from_translation(pos.extend(Z_BUSH + 0.5)),
            PowerUp { kind },
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, def, GameEntity);
}

/// 在世界坐标处生成一块钢墙（铲子道具给基地筑墙用）。
pub fn spawn_steel_at(commands: &mut Commands, pos: Vec2) {
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), Vec2::splat(32.0)),
            Transform::from_translation(pos.extend(Z_TILE)),
            SteelFC,
            Collider {
                size: Vec2::splat(32.0),
            },
            GameEntity,
        ))
        .id();
    attach_sprite_parts(commands, parent, &STEEL_TILE, GameEntity);
}
