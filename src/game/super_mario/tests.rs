use super::components::*;
use super::constants::*;
use super::geometry::tile_center;
use super::setup_actors::{spawn_koopa, spawn_player, spawn_powerup};
use super::*;
use crate::common::audio::PlaySfx;
use crate::common::input::ActionInputPlugin;
use crate::common::pixel_canvas::{InGameCamera, PixelCanvasConfig};
use crate::common::settings::{DisplayMode, GameplayProfile};
use crate::game::model::{GameKind, GameSession, SaveData};
use crate::game::pointer::GamePointer;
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

fn throwing_game() -> (App, Entity) {
    let (mut app, player) = game(Vec2::ZERO);
    app.init_resource::<Assets<Image>>()
        .init_resource::<crate::game::storybook::StoryArt>()
        .add_plugins(ActionInputPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GamePointer>()
        .add_systems(
            Update,
            (
                mario_sample_input,
                mario_player_input,
                mario_player_vs_koopa,
                mario_throw,
            )
                .chain(),
        );
    app.world_mut().spawn((InGameCamera, Transform::default()));
    (app, player)
}

#[test]
fn first_press_throws_without_a_powerup() {
    let (mut app, _) = throwing_game();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyJ);
    keys.press(KeyCode::KeyA);
    app.update();
    let world = app.world_mut();
    let shot = world
        .query::<&Projectile>()
        .single(world)
        .expect("开局即可投掷");
    assert_eq!(shot.kind, ProjectileKind::Acorn);
    assert!(shot.vel.x < 0.0);
}

#[test]
fn holding_primary_repeats_fire_but_stops_on_release() {
    let (mut app, player) = throwing_game();
    app.world_mut()
        .get_mut::<MarioPlayer>(player)
        .unwrap()
        .state = PowerState::Fire;
    let mut mouse = app.world_mut().resource_mut::<GamePointer>();
    mouse.click = Some(Vec2::X * 100.0);
    mouse.held = mouse.click;
    app.update();
    app.world_mut().resource_mut::<GamePointer>().click = None;
    for _ in 0..30 {
        app.update();
    }
    let world = app.world_mut();
    let count = world.query::<&Projectile>().iter(world).count();
    assert!(
        world
            .query::<&Projectile>()
            .iter(world)
            .all(|p| p.kind == ProjectileKind::Fire)
    );
    assert!((2..=3).contains(&count), "半秒发出 {count} 颗火球");
    world.resource_mut::<GamePointer>().held = None;
    for _ in 0..30 {
        app.update();
    }
    let world = app.world_mut();
    assert_eq!(world.query::<&Projectile>().iter(world).count(), count);
}

#[test]
fn a_flower_gives_fire_even_when_small() {
    let (mut app, player) = game(Vec2::ZERO);
    app.add_systems(Update, mario_player_vs_powerup);
    let world = app.world_mut();
    spawn_powerup(&mut world.commands(), Vec2::ZERO, PowerUpKind::FireFlower);
    world.flush();
    app.update();
    assert_eq!(
        app.world().get::<MarioPlayer>(player).unwrap().state,
        PowerState::Fire
    );
}

#[test]
fn touching_a_shell_keeps_it_until_the_next_press() {
    let (mut app, _) = throwing_game();
    let world = app.world_mut();
    spawn_koopa(&mut world.commands(), Vec2::X * 20.0, KoopaKind::Red);
    world.flush();
    let mut k = world.query::<&mut Koopa>().single_mut(world).unwrap();
    k.state = KoopaState::Shell;
    k.vel = Vec2::ZERO;
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Koopa>().single(world).unwrap().state,
        KoopaState::Carried
    );
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Koopa>().single(world).unwrap().vel.x,
        SHELL_SPEED
    );
    assert_eq!(world.query::<&Projectile>().iter(world).count(), 0);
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

#[test]
fn distant_enemies_wait_for_the_player() {
    let (mut app, _) = game(tile_center(1, 1));
    app.add_systems(
        Update,
        (mario_goomba_ai, mario_koopa_ai, mario_bowser_ai).chain(),
    );
    let world = app.world_mut();
    let far = tile_center(100, 1);
    setup_actors::spawn_goomba(&mut world.commands(), far);
    spawn_koopa(&mut world.commands(), far, KoopaKind::Green);
    setup_actors::spawn_bowser(&mut world.commands(), far);
    world.flush();
    app.update();
    let world = app.world_mut();
    for tr in world
        .query_filtered::<&Transform, Or<(With<Goomba>, With<Koopa>, With<Bowser>)>>()
        .iter(world)
    {
        assert_eq!(tr.translation.truncate(), far);
    }
}

#[test]
fn boss_can_only_award_the_defeat_bonus_once() {
    let (mut app, _) = game(Vec2::ZERO);
    app.add_systems(Update, mario_projectile_vs_bowser);
    let world = app.world_mut();
    setup_actors::spawn_bowser(&mut world.commands(), Vec2::ZERO);
    world.flush();
    world.query::<&mut Bowser>().single_mut(world).unwrap().hp = 1;
    for _ in 0..2 {
        world.spawn((
            Transform::default(),
            Projectile {
                kind: ProjectileKind::Fire,
                vel: Vec2::X,
                life: 1.0,
            },
        ));
    }
    app.update();
    assert_eq!(app.world().resource::<GameSession>().score, 5200);
}

#[test]
fn reaching_the_axe_protects_the_player_during_the_finish_sequence() {
    let (mut app, player) = game(Vec2::ZERO);
    app.add_systems(Update, mario_bowser_fireball_update);
    let world = app.world_mut();
    world.get_mut::<MarioPlayer>(player).unwrap().finished = true;
    world.spawn((
        Transform::default(),
        BowserFireball {
            vel: Vec2::X,
            life: 1.0,
        },
    ));
    app.update();
    assert_eq!(app.world().resource::<GameSession>().lives, 2);
}

#[test]
fn the_tenth_coin_awards_one_life_only_once() {
    let (mut app, _) = game(Vec2::ZERO);
    app.add_systems(Update, mario_collect_coins);
    app.world_mut().resource_mut::<MarioStage>().coins = 9;
    app.world_mut().spawn((Coin, Transform::default()));
    app.world_mut().resource_mut::<GameSession>().paused = true;
    app.update();
    assert_eq!(app.world().resource::<MarioStage>().coins, 9);
    app.world_mut().resource_mut::<GameSession>().paused = false;
    app.update();
    app.update();
    let session = app.world().resource::<GameSession>();
    assert_eq!((session.lives, session.score), (3, 200));
    assert_eq!(app.world().resource::<MarioStage>().coins, 10);
}

#[test]
fn a_shell_bounces_off_a_close_wall_without_hitting_its_thrower() {
    let (mut app, player) = throwing_game();
    app.add_systems(Update, mario_koopa_ai.before(mario_player_vs_koopa));
    let world = app.world_mut();
    world.spawn((
        Transform::from_xyz(33.0, 0.0, 0.0),
        Solid {
            size: Vec2::splat(TILE),
        },
    ));
    spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Green);
    world.flush();
    world.query::<&mut Koopa>().single_mut(world).unwrap().state = KoopaState::Carried;
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    for _ in 0..10 {
        app.update();
    }
    let world = app.world_mut();
    assert_eq!(world.get::<MarioPlayer>(player).unwrap().dead_timer, 0.0);
    assert_eq!(
        world.query::<&Koopa>().single(world).unwrap().vel.x,
        -SHELL_SPEED
    );
}

#[test]
fn a_held_shell_survives_pause_but_not_death() {
    let (mut app, player) = throwing_game();
    let world = app.world_mut();
    spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Green);
    world.flush();
    world.query::<&mut Koopa>().single_mut(world).unwrap().state = KoopaState::Carried;
    world.resource_mut::<GameSession>().paused = true;
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    app.update();
    app.world_mut().resource_mut::<GameSession>().paused = false;
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Koopa>().single(world).unwrap().state,
        KoopaState::Carried
    );
    world.get_mut::<MarioPlayer>(player).unwrap().dead_timer = 0.5;
    app.update();
    let world = app.world_mut();
    assert!(world.query::<&Koopa>().iter(world).next().is_none());
}

#[test]
fn throwing_a_shell_takes_two_health_points_and_contact_hurts_once() {
    let (mut app, _) = game(Vec2::ZERO);
    app.add_systems(
        Update,
        (mario_projectile_vs_bowser, mario_bowser_fireball_update).chain(),
    );
    let world = app.world_mut();
    setup_actors::spawn_bowser(&mut world.commands(), Vec2::ZERO);
    spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Green);
    world.flush();
    world.query::<&mut Koopa>().single_mut(world).unwrap().state =
        KoopaState::SlidingShell { hits: 0 };
    app.update();
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Bowser>().single(world).unwrap().hp,
        BOWSER_HP - 2
    );
    assert_eq!(world.resource::<GameSession>().lives, 1);
    assert_eq!(world.resource::<GameSession>().score, 200);
}

#[test]
fn sliding_shell_combo_scores_each_target_once() {
    let (mut app, _) = game(Vec2::ZERO);
    app.insert_resource(crate::common::render::UiFont(default()))
        .add_systems(Update, mario_shell_kills);
    let world = app.world_mut();
    spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Green);
    world.flush();
    world.query::<&mut Koopa>().single_mut(world).unwrap().state =
        KoopaState::SlidingShell { hits: 0 };
    setup_actors::spawn_goomba(&mut world.commands(), Vec2::ZERO);
    world.flush();
    app.update();
    assert_eq!(app.world().resource::<GameSession>().score, 200);
    let world = app.world_mut();
    spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Red);
    world.flush();
    app.update();
    app.update();
    assert_eq!(app.world().resource::<GameSession>().score, 600);
}

#[test]
fn acorn_retracts_a_walking_turtle_while_fire_defeats_it() {
    for kind in [ProjectileKind::Acorn, ProjectileKind::Fire] {
        let (mut app, _) = game(Vec2::ZERO);
        app.add_systems(Update, mario_projectile_update);
        let world = app.world_mut();
        spawn_koopa(&mut world.commands(), Vec2::ZERO, KoopaKind::Green);
        world.flush();
        world.spawn((
            Transform::default(),
            Projectile {
                kind,
                vel: Vec2::X,
                life: 1.0,
            },
        ));
        app.update();
        let world = app.world_mut();
        assert!(world.query::<&Projectile>().iter(world).next().is_none());
        let (k, tr) = world.query::<(&Koopa, &Transform)>().single(world).unwrap();
        match kind {
            ProjectileKind::Acorn => {
                assert_eq!(k.state, KoopaState::Shell);
                assert_eq!(tr.translation.y - SHELL_H * 0.5, -KOOPA_H * 0.5);
            }
            ProjectileKind::Fire => {
                assert!(k.dead);
                assert_eq!(world.resource::<GameSession>().score, 200);
            }
        }
    }
}

#[test]
fn the_star_does_not_defeat_a_carried_shell() {
    let (mut app, player) = game(Vec2::ZERO);
    app.add_systems(Update, mario_player_vs_koopa);
    let world = app.world_mut();
    world.get_mut::<MarioPlayer>(player).unwrap().invincible = 9.0;
    spawn_koopa(&mut world.commands(), Vec2::X * 20.0, KoopaKind::Green);
    world.flush();
    world.query::<&mut Koopa>().single_mut(world).unwrap().state = KoopaState::Carried;
    app.update();
    let world = app.world_mut();
    assert!(!world.query::<&Koopa>().single(world).unwrap().dead);
    assert_eq!(world.resource::<GameSession>().score, 0);
}
