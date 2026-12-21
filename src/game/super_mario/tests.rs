use super::components::*;
use super::constants::*;
use super::geometry::tile_center;
use super::setup_actors::spawn_player;
use super::*;
use crate::common::audio::PlaySfx;
use crate::common::pixel_canvas::{InGameCamera, PixelCanvasConfig};
use crate::common::settings::{DisplayMode, GameplayProfile};
use crate::game::model::{GameKind, GameSession, SaveData};
use bevy::prelude::*;
use std::time::Duration;

fn game(spawn: Vec2) -> (App, Entity) {
    let mut app = App::new();
    let mut clock = Time::<()>::default();
    clock.advance_by(Duration::from_secs_f64(1.0 / 60.0));
    app.insert_resource(clock)
        .add_message::<PlaySfx>()
        .init_resource::<SaveData>()
        .init_resource::<MarioControls>()
        .insert_resource(GameSession {
            kind: GameKind::SuperMario,
            level: 3,
            score: 0,
            lives: 2,
            paused: false,
            finished: false,
            won: false,
            status: String::new(),
        })
        .insert_resource(MarioStage {
            time_left: LEVEL_TIME,
            coins: 0,
            level: 3,
            finish_timer: 0.0,
            player_spawn: spawn,
            next_checkpoint_x: 40.0 * TILE,
        });
    let world = app.world_mut();
    spawn_player(&mut world.commands(), spawn);
    world.flush();
    let player = world
        .query_filtered::<Entity, With<MarioPlayer>>()
        .single(world)
        .unwrap();
    (app, player)
}

#[test]
fn respawn_after_scrolling_returns_player_to_view() {
    for mode in [DisplayMode::Classic4x3, DisplayMode::Widescreen16x9] {
        let spawn = tile_center(1, 1) + Vec2::Y * (PLAYER_H - TILE) * 0.5;
        let (mut app, player) = game(spawn);
        app.insert_resource(PixelCanvasConfig {
            display_mode: mode,
            ..default()
        })
        .add_systems(Update, (mario_respawn, mario_camera_follow).chain());
        let world = app.world_mut();
        let cam = world
            .spawn((InGameCamera, Transform::from_xyz(2300.0, 0.0, 0.0)))
            .id();
        world.get_mut::<Transform>(player).unwrap().translation.x = 2300.0;
        world.get_mut::<MarioPlayer>(player).unwrap().dead_timer = 0.01;
        app.update();
        let world = app.world();
        assert_eq!(
            world
                .get::<Transform>(player)
                .unwrap()
                .translation
                .truncate(),
            spawn
        );
        assert_eq!(
            world.get::<Transform>(cam).unwrap().translation.x,
            mode.world_width() * 0.5
        );
        assert!(world.get::<MarioPlayer>(player).unwrap().invincible > 0.0);
        assert_eq!(world.get::<Children>(player).unwrap().len(), 1);
    }
}

#[test]
fn assist_does_not_save_a_checkpoint_over_a_gap() {
    let (mut app, player) = game(Vec2::ZERO);
    app.add_systems(Update, mario_checkpoint_update);
    let world = app.world_mut();
    world.resource_mut::<SaveData>().settings.gameplay_profile = GameplayProfile::Assist;
    let center = tile_center(42, 5);
    let platform = world
        .spawn((
            Transform::from_translation(center.extend(0.0)),
            Solid {
                size: Vec2::splat(TILE),
            },
            MovingPlatform {
                center,
                vel: Vec2::Y,
                vertical: true,
                last_dx: 0.0,
                last_dy: 0.0,
            },
        ))
        .id();
    let feet = center + Vec2::Y * TILE * 0.5;
    world.get_mut::<Transform>(player).unwrap().translation =
        (feet + Vec2::Y * BIG_PLAYER_H * 0.5).extend(0.0);
    let mut p = world.get_mut::<MarioPlayer>(player).unwrap();
    p.on_ground = true;
    p.state = PowerState::Big;
    app.update();
    assert_eq!(
        app.world().resource::<MarioStage>().player_spawn,
        Vec2::ZERO
    );
    app.world_mut()
        .entity_mut(platform)
        .remove::<MovingPlatform>()
        .insert(StoneTile);
    app.update();
    assert_eq!(
        app.world().resource::<MarioStage>().player_spawn,
        feet + Vec2::Y * PLAYER_H * 0.5
    );
}

// 隔离敌人，只用普通步速跑实际的 60 Hz 跳跃、平台、地形碰撞和岩浆判定。
#[test]
fn all_four_routes_can_be_crossed_at_walking_speed() {
    for (level, map) in [
        (1, levels::build_level_1_1()),
        (2, levels::build_level_1_2()),
        (3, levels::build_level_1_3()),
        (4, levels::build_level_1_4()),
    ] {
        let spawn = tile_center(1, 1) + Vec2::Y * (PLAYER_H - TILE) * 0.5;
        let (mut app, player) = game(spawn);
        app.add_systems(
            Update,
            (
                mario_player_input,
                mario_platform_update,
                mario_physics,
                mario_lava_check,
            )
                .chain(),
        );
        let world = app.world_mut();
        let mut goal = None;
        for (row, tiles) in map.iter().rev().enumerate() {
            for (col, tile) in tiles.iter().enumerate() {
                let pos = tile_center(col as i32, row as i32);
                let tr = Transform::from_translation(pos.extend(0.0));
                match tile {
                    'G' | 'S' | 'U' | '*' | 'D' | 'Q' | 'B' | 'p' => {
                        world.spawn((
                            tr,
                            Solid {
                                size: Vec2::splat(TILE),
                            },
                        ));
                    }
                    'L' => setup_terrain::spawn_moving_platform(&mut world.commands(), pos, true),
                    'l' => setup_terrain::spawn_lava(&mut world.commands(), pos),
                    'F' | 'A' => goal = Some(pos),
                    'M' => assert_eq!(pos + Vec2::Y * (PLAYER_H - TILE) * 0.5, spawn),
                    _ => {}
                }
            }
        }
        world.flush();
        let goal = goal.unwrap();
        world.resource_mut::<MarioControls>().horizontal = 1.0;
        let mut reached = false;
        for _ in 0..3000 {
            let world = app.world_mut();
            let pos = world
                .get::<Transform>(player)
                .unwrap()
                .translation
                .truncate();
            let p = world.get::<MarioPlayer>(player).unwrap();
            assert_eq!(
                p.dead_timer,
                0.0,
                "第 {level} 关在第 {:.1} 列掉落",
                pos.x / TILE
            );
            if (pos.x - goal.x).abs() < 16.0
                && (level < 4 || (pos.y - goal.y).abs() < PLAYER_H * 0.5)
            {
                reached = true;
                break;
            }
            if p.on_ground {
                let ahead = pos + Vec2::new(0.8 * TILE, -PLAYER_H * 0.5);
                let mut supported = false;
                let mut obstacle = false;
                for (t, solid) in world.query::<(&Transform, &Solid)>().iter(world) {
                    if (t.translation.x - ahead.x).abs() <= solid.size.x * 0.5 {
                        let dy = t.translation.y - ahead.y;
                        supported |= (dy + solid.size.y * 0.5).abs() < 0.1;
                        obstacle |= (dy - solid.size.y * 0.5).abs() < 0.1;
                    }
                }
                if !supported || obstacle {
                    let mut controls = world.resource_mut::<MarioControls>();
                    controls.jump_buffer_ticks = 1;
                    controls.jump_held = level != 4;
                }
            }
            app.update();
        }
        let end = app.world().get::<Transform>(player).unwrap().translation.x / TILE;
        assert!(reached, "第 {level} 关停在第 {end:.1} 列");
    }
}

#[test]
fn descending_lift_keeps_player_grounded_and_ready_to_jump() {
    let center = Vec2::new(200.0, 0.0);
    let (mut app, player) = game(center + Vec2::Y * ((PLATFORM_H + PLAYER_H) * 0.5));
    app.add_systems(
        Update,
        (mario_player_input, mario_platform_update, mario_physics).chain(),
    );
    let world = app.world_mut();
    world.get_mut::<MarioPlayer>(player).unwrap().on_ground = true;
    world.spawn((
        Transform::from_translation(center.extend(0.0)),
        Solid {
            size: Vec2::new(PLATFORM_W, PLATFORM_H),
        },
        MovingPlatform {
            center,
            vel: Vec2::NEG_Y * PLATFORM_SPEED,
            vertical: true,
            last_dx: 0.0,
            last_dy: 0.0,
        },
    ));
    for _ in 0..40 {
        app.update();
        assert!(app.world().get::<MarioPlayer>(player).unwrap().on_ground);
    }
    app.world_mut()
        .resource_mut::<MarioControls>()
        .jump_buffer_ticks = 1;
    app.update();
    assert!(app.world().get::<MarioPlayer>(player).unwrap().vel.y > 0.0);
}
