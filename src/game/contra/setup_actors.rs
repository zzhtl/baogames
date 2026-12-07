use bevy::prelude::*;

use crate::common::render::UiFont;
use crate::game::model::GameEntity;
use crate::game::storybook::collection::CollectionArt;

use super::components::*;
use super::constants::*;
use super::palette::*;
use super::resources::*;

pub fn spawn_player(commands: &mut Commands, pos: Vec2) {
    let player = commands
        .spawn((
            Sprite::from_color(Color::NONE, Vec2::new(PLAYER_W, PLAYER_H)),
            Transform::from_translation(pos.extend(Z_PLAYER)),
            ContraPlayer {
                vel: Vec2::ZERO,
                on_ground: false,
                coyote_ticks: 0,
                prone: false,
                facing: 1.0,
                aim: AimDir::Right,
                weapon: Weapon::M,
                fire_cd: 0.0,
                dead_timer: 0.0,
                invincible: 1.0,
                finish: false,
                pose: ContraPlayerPose::Stand,
                visual_t: 0.0,
                landing_t: 0.0,
            },
            GameEntity,
        ))
        .id();
    commands.spawn((
        CollectionArt::ranger(0, Vec2::splat(PLAYER_H + 2.0)),
        Transform::from_xyz(0.0, 0.0, 0.05),
        RangerVisual,
        GameEntity,
        ChildOf(player),
    ));
}

pub fn spawn_enemy(commands: &mut Commands, mark: &EnemySpawnMark) {
    let vy = if matches!(mark.kind, EnemyKind::Jumper) {
        -120.0
    } else {
        0.0
    };
    let frame = match mark.kind {
        EnemyKind::Soldier => 4,
        EnemyKind::Sniper => 5,
        EnemyKind::Jumper => 6,
        EnemyKind::Heavy => 7,
        EnemyKind::Gunner => 8,
    };
    let hp = match mark.kind {
        EnemyKind::Heavy => 3,
        EnemyKind::Gunner => 2,
        _ => 1,
    };
    commands.spawn((
        CollectionArt::ranger(frame, Vec2::splat(ENEMY_H + 2.0)),
        Transform::from_translation(mark.pos.extend(Z_ENEMY)),
        ContraEnemy {
            kind: mark.kind,
            vel: Vec2::new(0.0, vy),
            on_ground: false,
            facing: mark.facing,
            fire_cd: match mark.kind {
                EnemyKind::Sniper => 0.6,
                EnemyKind::Gunner => 0.5,
                _ => 1.2,
            },
            ai_t: 0.0,
            hp,
            hit_t: 0.0,
            recoil_t: 0.0,
        },
        GameEntity,
    ));
}

pub fn spawn_falcon(commands: &mut Commands, mark: &FalconMark) {
    let parent = commands
        .spawn((
            CollectionArt::ranger(9, Vec2::splat(FALCON_W)),
            Transform::from_translation(mark.start.extend(Z_PICKUP + 0.1)),
            ContraFalcon {
                vel: Vec2::new(mark.vx, 0.0),
                weapon: mark.weapon,
            },
            GameEntity,
        ))
        .id();
    // 爪间携带的武器色圆点（动态，照所投武器染色）
    commands
        .spawn((
            Sprite::from_color(mark.weapon.pickup_color(), Vec2::new(5.0, 3.0)),
            Transform::from_translation(Vec3::new(4.0, -1.0, 0.08)),
            GameEntity,
        ))
        .insert(ChildOf(parent));
}

pub fn spawn_pickup(commands: &mut Commands, font: &UiFont, pos: Vec2, weapon: Weapon) {
    let parent = commands
        .spawn((
            Sprite::from_color(weapon.pickup_color(), Vec2::new(PICKUP_SIZE, PICKUP_SIZE)),
            Transform::from_translation(pos.extend(Z_PICKUP)),
            ContraPickup {
                weapon,
                vel_y: 0.0,
                on_ground: false,
                pulse: 0.0,
            },
            GameEntity,
        ))
        .id();
    commands
        .spawn((
            Sprite::from_color(COLOR_PICKUP_BG, Vec2::splat(PICKUP_SIZE - 6.0)),
            Transform::from_translation(Vec3::new(0.0, 0.0, Z_PICKUP + 0.05)),
            GameEntity,
        ))
        .insert(ChildOf(parent));
    commands
        .spawn((
            Text2d::new(weapon.letter()),
            TextFont::from_font_size(14.0).with_font(font.0.clone()),
            TextColor(weapon.pickup_color()),
            Transform::from_translation(Vec3::new(0.0, 0.0, Z_PICKUP + 0.10)),
            GameEntity,
        ))
        .insert(ChildOf(parent));
}

pub fn spawn_explosion(commands: &mut Commands, pos: Vec2, size: f32, life: f32) {
    commands.spawn((
        Sprite::from_color(COLOR_EXPL_HOT, Vec2::splat(size)),
        Transform::from_translation(pos.extend(Z_EXPL)),
        ContraExplosion {
            t: 0.0,
            max_t: life,
            size,
        },
        GameEntity,
    ));
}

pub fn spawn_muzzle_flash(commands: &mut Commands, pos: Vec2, dir: Vec2) {
    let max_life = 0.055;
    commands.spawn((
        Sprite::from_color(COLOR_EXPL_HOT, Vec2::new(13.0, 4.0)),
        Transform::from_translation(pos.extend(Z_EXPL))
            .with_rotation(Quat::from_rotation_z(dir.y.atan2(dir.x))),
        ContraMuzzleFlash {
            life: max_life,
            max_life,
        },
        GameEntity,
    ));
}

pub fn spawn_player_bullet(commands: &mut Commands, pos: Vec2, dir: Vec2, weapon: Weapon) {
    let (size, color, speed, life) = match weapon {
        Weapon::F => (FLAME_SIZE, COLOR_FLAME_CORE, FLAME_SPEED, BULLET_LIFE * 0.8),
        Weapon::L => (LASER_SIZE, COLOR_LASER, LASER_SPEED, BULLET_LIFE),
        Weapon::S => (
            BULLET_BIG_SIZE,
            COLOR_BULLET_P,
            PLAYER_BULLET_SPEED,
            BULLET_LIFE,
        ),
        _ => (BULLET_SIZE, COLOR_BULLET_P, PLAYER_BULLET_SPEED, BULLET_LIFE),
    };
    commands.spawn((
        Sprite::from_color(color, Vec2::splat(size)),
        Transform::from_translation(pos.extend(Z_BULLET)),
        ContraBullet {
            vel: dir.normalize_or_zero() * speed,
            from_player: true,
            weapon,
            life,
        },
        GameEntity,
    ));
}

pub fn spawn_enemy_bullet(commands: &mut Commands, pos: Vec2, dir: Vec2) {
    commands.spawn((
        Sprite::from_color(COLOR_BULLET_E, Vec2::splat(BULLET_SIZE)),
        Transform::from_translation(pos.extend(Z_BULLET)),
        ContraBullet {
            vel: dir.normalize_or_zero() * ENEMY_BULLET_SPEED,
            from_player: false,
            weapon: Weapon::M,
            life: BULLET_LIFE * 1.4,
        },
        GameEntity,
    ));
}

pub fn spawn_boss(commands: &mut Commands, x: f32, hp: i32) {
    let center_y = GROUND_TOP + BOSS_H * 0.5;
    let boss = commands
        .spawn((
            CollectionArt::ranger(10, Vec2::new(BOSS_W, BOSS_H)),
            Transform::from_xyz(x, center_y, Z_BOSS),
            ContraBoss {
                hp,
                die_t: 0.0,
                flash_t: 0.0,
                spawn_t: 0.0,
            },
            GameEntity,
        ))
        .id();
    // 四角标明可命中的核心边缘，保留中间发光的图案。
    let edge = BOSS_CORE_SIZE * 0.5 - 2.0;
    for x_sign in [-1.0, 1.0] {
        for y_sign in [-1.0, 1.0] {
            for (size, offset) in [
                (Vec2::new(10.0, 3.0), Vec2::new(-3.5 * x_sign, 0.0)),
                (Vec2::new(3.0, 10.0), Vec2::new(0.0, -3.5 * y_sign)),
            ] {
                let pos = Vec2::new(x_sign, y_sign) * edge + offset;
                commands.spawn((
                    Sprite::from_color(Color::srgb(1.0, 0.89, 0.47), size),
                    Transform::from_translation(pos.extend(0.13)),
                    GameEntity,
                    ChildOf(boss),
                ));
            }
        }
    }
    commands
        .spawn((
            Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.0), Vec2::splat(48.0)),
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.18)),
            ContraBossFlash,
            GameEntity,
        ))
        .insert(ChildOf(boss));
    let turret_offsets = [80.0_f32, -80.0];
    for dy in turret_offsets {
        let turret = commands
            .spawn((
                Sprite::from_color(COLOR_TURRET, Vec2::new(TURRET_W, TURRET_H)),
                Transform::from_translation(Vec3::new(x - 24.0, center_y + dy, Z_BOSS + 0.3)),
                ContraTurret {
                    fire_cd: 0.8,
                    hp: TURRET_HP,
                    hit_t: 0.0,
                },
                GameEntity,
            ))
            .id();
        commands
            .spawn((
                Sprite::from_color(COLOR_TURRET_BARREL, Vec2::new(20.0, 8.0)),
                Transform::from_translation(Vec3::new(-32.0, 0.0, 0.02)),
                GameEntity,
            ))
            .insert(ChildOf(turret));
    }
}
