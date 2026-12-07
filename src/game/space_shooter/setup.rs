use bevy::prelude::*;
use rand::prelude::*;
use std::time::Duration;

use crate::common::px::{px, snap};
use crate::common::render::{UiFont, attach_sprite_parts, rect};
use crate::game::hud::hud_text;
use crate::game::model::{Collider, GameEntity, GameKind, Lifetime};
use crate::game::storybook::{self, StoryArt, collection::CollectionArt};

use super::components::*;
use super::constants::*;
use super::resources::{SpaceControls, SpaceState};
use super::sprites::{POWERUP_P, SHIP_PLAYER};
use super::waves::build_wave;

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    bindings: &crate::common::settings::PlayerBindings,
) {
    commands.insert_resource(SpaceControls::default());
    paint_background(commands, art);
    spawn_starfield(commands);

    spawn_player_ship(commands, Vec2::new(PLAYER_RESPAWN_X, PLAYER_RESPAWN_Y));
    spawn_hud(commands, font, art, hud_root);
    use crate::common::settings::InputAction;
    let roll = bindings.binding(InputAction::Secondary).keyboard.label();
    art.arcade_controls(commands, font, hud_root, bindings, &format!("{roll}　翻滚"));

    commands.insert_resource(SpaceState {
        power: 1,
        rolls: 3,
        wave_idx: 0,
        wave_clock: 0.0,
        pending: build_wave(0, level),
        wave_in_progress: true,
        between_wave_clock: 0.0,
        boss_spawned: false,
        boss_defeated: false,
        boss_hp_max: 0,
        message: format!("第 {} 关 — 准备", level),
        message_clock: 2.5,
    });
}

fn paint_background(commands: &mut Commands, art: &StoryArt) {
    let center = Vec2::new(PLAY_OFFSET_X, 0.0);
    let size = Vec2::new(PLAY_W, PLAY_H);
    art.plaque(
        commands,
        center,
        size + Vec2::splat(7.0),
        Color::srgb(0.25, 0.40, 0.58),
        storybook::INK,
        Z_SPACE_BG - 0.4,
    );
    let mut field = StoryArt::picture(&art.collection.cosmos, size);
    field.rect = Some(Rect::new(0.0, 0.0, 640.0, 720.0));
    field.color = Color::srgb(0.83, 0.86, 0.93);
    commands.spawn((
        field,
        Transform::from_translation(center.extend(Z_SPACE_BG)),
        GameEntity,
    ));
}

fn spawn_starfield(commands: &mut Commands) {
    let mut rng = thread_rng();
    for _ in 0..70 {
        let x = snap(rng.gen_range(PLAY_LEFT + px(2.0)..PLAY_RIGHT - px(2.0)));
        let y = snap(rng.gen_range(PLAY_BOTTOM..PLAY_TOP));
        let layer: u8 = rng.gen_range(0..3);
        // 尺寸必须是整画布像素：原来的 1.5~2.6 世界单位只有 0.5~0.87 像素，
        // Msaa::Off 下整片星空直接不可见，战场是纯黑的。
        let (size, brightness, speed) = match layer {
            0 => (px(1.0), 0.34, 50.0),
            1 => (px(1.0), 0.62, 90.0),
            _ => (px(2.0), 0.92, 140.0),
        };
        let mut cmd = rect(
            commands,
            Vec2::new(x, y),
            Vec2::splat(size),
            Color::srgb(brightness, brightness, brightness * 0.95),
            GameEntity,
        );
        cmd.insert(SpaceStar { speed });
        let mut t = Transform::from_translation(Vec3::new(x, y, Z_STAR));
        t.scale = Vec3::splat(1.0);
        cmd.insert(t);
    }
}

fn spawn_hud(commands: &mut Commands, font: &UiFont, art: &StoryArt, root: Entity) {
    art.arcade_panel(commands, font, root, GameKind::SpaceShooter);
    for (i, (label, marker)) in [
        ("得分", SpaceHud::Score),
        ("纪录", SpaceHud::Record),
        ("爱心", SpaceHud::Lives),
        ("火力", SpaceHud::Power),
        ("可翻滚", SpaceHud::Rolls),
        ("波次", SpaceHud::Wave),
        ("对手", SpaceHud::Opponents),
    ]
    .into_iter()
    .enumerate()
    {
        art.arcade_row(commands, font, root, i, label, marker);
    }
    hud_text(
        commands,
        font,
        root,
        "",
        Vec2::new(PLAY_OFFSET_X, PLAY_TOP - 42.0),
        20.0,
        storybook::CREAM,
        SpaceMessageText,
    );
}

pub fn spawn_player_ship(commands: &mut Commands, pos: Vec2) {
    let parent = commands
        .spawn((
            CollectionArt::vehicle(6, Vec2::splat(SHIP_PLAYER.size.y + 3.0)),
            Transform::from_translation(pos.extend(Z_PLAYER)),
            GameEntity,
            SpaceShipPlayer {
                fire_cd_left: 0.0,
                invincible_left: PLAYER_INVINCIBLE,
                blink_phase: 0.0,
                roll_left: 0.0,
                recoil_left: 0.0,
                move_dir: Vec2::ZERO,
            },
            Collider {
                size: Vec2::new(14.0, 22.0),
            },
        ))
        .id();
    commands.spawn((
        Sprite::from_color(Color::srgb(0.35, 0.85, 1.0), Vec2::new(6.0, 11.0)),
        Transform::from_translation(Vec3::new(0.0, -19.0, -0.05)),
        SpaceEngineFlame,
        ChildOf(parent),
        GameEntity,
    ));
}

pub fn spawn_enemy(
    commands: &mut Commands,
    kind: EnemyKind,
    pos: Vec2,
    drops_power: bool,
) -> Entity {
    let frame = match kind {
        EnemyKind::Scout => 7,
        EnemyKind::Sniper => 8,
        EnemyKind::Bomber => 9,
        EnemyKind::Carrier => 10,
        EnemyKind::Boss => 11,
    };
    let mut sprite = CollectionArt::vehicle(frame, kind.size());
    sprite.flip_y = true;
    commands
        .spawn((
            sprite,
            Transform::from_translation(pos.extend(Z_ENEMY)),
            GameEntity,
            SpaceEnemy {
                kind,
                hp: kind.hp(),
                points: kind.points(),
                fire_cd_left: kind.initial_cd(),
                time_alive: 0.0,
                spawn_x: pos.x,
                drops_power,
                hit_flash_left: 0.0,
            },
            Collider {
                size: kind.collider(),
            },
        ))
        .id()
}

pub fn spawn_bullet(
    commands: &mut Commands,
    pos: Vec2,
    vel: Vec2,
    from_player: bool,
    damage: i32,
    color: Color,
    size: Vec2,
) {
    commands.spawn((
        Sprite::from_color(color, size),
        Transform::from_translation(pos.extend(Z_BULLET)),
        GameEntity,
        SpaceBullet {
            vel,
            from_player,
            damage,
        },
        Collider { size: size * 0.85 },
    ));
}

pub fn spawn_muzzle_flash(commands: &mut Commands, pos: Vec2) {
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.95, 0.55), Vec2::new(12.0, 18.0)),
        Transform::from_translation(pos.extend(Z_PARTICLE)),
        GameEntity,
        SpaceMuzzleFlash,
        Lifetime(Timer::new(Duration::from_millis(70), TimerMode::Once)),
    ));
}

pub fn spawn_powerup(commands: &mut Commands, pos: Vec2) {
    let parent = commands
        .spawn((
            Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.0), POWERUP_P.size),
            Transform::from_translation(pos.extend(Z_POWERUP)),
            GameEntity,
            SpacePowerUp,
            Collider {
                size: Vec2::splat(22.0),
            },
        ))
        .id();
    attach_sprite_parts(commands, parent, &POWERUP_P, GameEntity);
}

pub fn spawn_explosion(commands: &mut Commands, pos: Vec2, big: bool) {
    let count = if big { 14 } else { 6 };
    let mut rng = thread_rng();
    let base_color = if big {
        Color::srgb(1.0, 0.65, 0.28)
    } else {
        Color::srgb(1.0, 0.78, 0.42)
    };
    commands.spawn((
        Sprite::from_color(base_color, Vec2::splat(if big { 60.0 } else { 28.0 })),
        Transform::from_translation(pos.extend(Z_PARTICLE)),
        GameEntity,
        SpaceExplosionParticle { grows: true },
        Lifetime(Timer::new(Duration::from_millis(180), TimerMode::Once)),
    ));
    for _ in 0..count {
        let dx = rng.gen_range(-1.0..1.0);
        let dy = rng.gen_range(-1.0..1.0);
        let off = Vec2::new(dx, dy) * if big { 28.0 } else { 14.0 };
        let size = if big {
            rng.gen_range(8.0..16.0)
        } else {
            rng.gen_range(4.0..9.0)
        };
        commands.spawn((
            Sprite::from_color(
                Color::srgb(1.0, rng.gen_range(0.55..0.92), rng.gen_range(0.18..0.45)),
                Vec2::splat(size),
            ),
            Transform::from_translation((pos + off).extend(Z_PARTICLE)),
            GameEntity,
            SpaceExplosionParticle { grows: false },
            Lifetime(Timer::new(
                Duration::from_millis(rng.gen_range(180..360)),
                TimerMode::Once,
            )),
        ));
    }
}

pub fn spawn_hit_spark(commands: &mut Commands, pos: Vec2) {
    for rotation in [0.0, std::f32::consts::FRAC_PI_2] {
        commands.spawn((
            Sprite::from_color(Color::srgb(1.0, 0.95, 0.65), Vec2::new(16.0, 3.0)),
            Transform::from_translation(pos.extend(Z_PARTICLE))
                .with_rotation(Quat::from_rotation_z(rotation)),
            GameEntity,
            SpaceExplosionParticle { grows: false },
            Lifetime(Timer::new(Duration::from_millis(90), TimerMode::Once)),
        ));
    }
}
