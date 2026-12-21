use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::game::model::{Collider, GameKind, GameSession};

use super::super::components::*;
use super::super::constants::BM_RESPAWN_TIME;
use super::super::geometry::aabb_overlap;
use super::super::resources::BMStage;

pub fn bm_flame_damage(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut stage: ResMut<BMStage>,
    flames: Query<(&Transform, &Collider), With<BMFlame>>,
    enemies: Query<(Entity, &Transform, &Collider, &BMEnemy)>,
    mut players: Query<(Entity, &Transform, &Collider, &mut BMPlayer)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    let flame_data: Vec<(Vec2, Vec2)> = flames
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.size))
        .collect();
    if flame_data.is_empty() {
        return;
    }

    for (enemy_e, et, ec, enemy) in &enemies {
        let ep = et.translation.truncate();
        for (fp, fs) in &flame_data {
            if aabb_overlap(ep, ec.size, *fp, *fs) {
                session.score += enemy.kind.score();
                stage.defeated += 1;
                commands.entity(enemy_e).despawn();
                sfx.write(PlaySfx(SfxKind::Hit));
                break;
            }
        }
    }

    for (player_e, pt, pc, mut player) in &mut players {
        if player.invuln > 0.0 {
            continue;
        }
        let pp = pt.translation.truncate();
        for (fp, fs) in &flame_data {
            if aabb_overlap(pp, pc.size, *fp, *fs) {
                hurt_player(&mut commands, &mut stage, player_e, &mut player);
                sfx.write(PlaySfx(SfxKind::Hit));
                break;
            }
        }
    }
}

pub fn bm_flame_burn_powerups(
    mut commands: Commands,
    session: Res<GameSession>,
    flames: Query<(&Transform, &Collider), With<BMFlame>>,
    mut powerups: Query<(Entity, &Transform, &Collider, &mut BMPowerup)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    let flame_data: Vec<(Vec2, Vec2)> = flames
        .iter()
        .map(|(transform, collider)| (transform.translation.truncate(), collider.size))
        .collect();
    for (entity, transform, collider, mut item) in &mut powerups {
        let position = transform.translation.truncate();
        let burning = flame_data.iter().any(|(flame_position, flame_size)| {
            aabb_overlap(position, collider.size, *flame_position, *flame_size)
        });
        // 等揭开道具的火焰完全熄灭，之后再被炸到才销毁。
        if !burning {
            item.fresh = false;
        } else if !item.fresh {
            commands.entity(entity).despawn();
            sfx.write(PlaySfx(SfxKind::Hit));
        }
    }
}

pub fn bm_enemy_touch(
    mut commands: Commands,
    session: Res<GameSession>,
    mut stage: ResMut<BMStage>,
    enemies: Query<(&Transform, &Collider), With<BMEnemy>>,
    mut players: Query<(Entity, &Transform, &Collider, &mut BMPlayer)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    let enemy_data: Vec<(Vec2, Vec2)> = enemies
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.size))
        .collect();
    for (player_e, pt, pc, mut player) in &mut players {
        if player.invuln > 0.0 {
            continue;
        }
        let pp = pt.translation.truncate();
        for (ep, es) in &enemy_data {
            if aabb_overlap(pp, pc.size, *ep, *es) {
                hurt_player(&mut commands, &mut stage, player_e, &mut player);
                sfx.write(PlaySfx(SfxKind::Hit));
                break;
            }
        }
    }
}

pub fn bm_powerup_pickup(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut stage: ResMut<BMStage>,
    powerups: Query<(Entity, &Transform, &Collider, &BMPowerup)>,
    mut players: Query<(&Transform, &Collider, &mut BMPlayer)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BombMaze || session.paused || session.finished {
        return;
    }
    let mut consumed: Vec<Entity> = Vec::new();
    for (item_e, it, ic, powerup) in &powerups {
        let ip = it.translation.truncate();
        for (pt, pc, mut player) in &mut players {
            if aabb_overlap(ip, ic.size, pt.translation.truncate(), pc.size) {
                player.apply_powerup(powerup.kind);
                stage.notify(match powerup.kind {
                    PowerupKind::Bomb => "弹量增加，可以连放多颗炸弹",
                    PowerupKind::Fire => "火力增加，记得躲远一点",
                    PowerupKind::Speed => "速度提升，跑得更快了",
                    PowerupKind::BombPass => "穿弹鞋，可以穿过炸弹",
                    PowerupKind::Detonator => "遥控器到手，躲好后用动作二引爆",
                });
                session.score += 50;
                consumed.push(item_e);
                sfx.write(PlaySfx(SfxKind::Powerup));
                break;
            }
        }
    }
    for e in consumed {
        commands.entity(e).despawn();
    }
}

fn hurt_player(
    commands: &mut Commands,
    stage: &mut BMStage,
    entity: Entity,
    player: &mut BMPlayer,
) {
    commands.entity(entity).despawn();
    apply_death(stage, player.id);
}

/// 把"扣一条命 + 安排复活"的纯逻辑剥出来便于单测。
/// 约定：lives < 0 表示永久死亡；spawner 据此停止复活，exit 据此判定 game over。
pub(super) fn apply_death(stage: &mut BMStage, player_id: usize) {
    if player_id == 0 {
        stage.p1_lives -= 1;
        if stage.p1_lives >= 0 {
            stage.p1_respawn = BM_RESPAWN_TIME;
        }
    } else {
        stage.p2_lives -= 1;
        if stage.p2_lives >= 0 {
            stage.p2_respawn = BM_RESPAWN_TIME;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_stage() -> BMStage {
        BMStage {
            two_player: true,
            p2_lives: 3,
            ..BMStage::new(1)
        }
    }

    #[test]
    fn death_decrements_lives_and_arms_respawn() {
        let mut s = fresh_stage();
        apply_death(&mut s, 0);
        assert_eq!(s.p1_lives, 2);
        assert!((s.p1_respawn - BM_RESPAWN_TIME).abs() < 1e-3);
        // p2 不受影响
        assert_eq!(s.p2_lives, 3);
        assert_eq!(s.p2_respawn, 0.0);
    }

    #[test]
    fn last_life_still_arms_respawn() {
        let mut s = fresh_stage();
        s.p1_lives = 1;
        apply_death(&mut s, 0);
        // 减到 0 仍 >=0 → 允许复活
        assert_eq!(s.p1_lives, 0);
        assert!(s.p1_respawn > 0.0);
    }

    #[test]
    fn lives_below_zero_does_not_arm_respawn() {
        let mut s = fresh_stage();
        s.p1_lives = 0;
        apply_death(&mut s, 0);
        // 减到 -1 → 永久死亡，不应再设置 respawn
        assert_eq!(s.p1_lives, -1);
        assert_eq!(s.p1_respawn, 0.0);
    }

    #[test]
    fn death_affects_player2_independently() {
        let mut s = fresh_stage();
        apply_death(&mut s, 1);
        assert_eq!(s.p2_lives, 2);
        assert!(s.p2_respawn > 0.0);
        assert_eq!(s.p1_lives, 3);
    }
}

#[test]
fn newly_uncovered_powerup_survives_the_blast_that_revealed_it() {
    let mut app = App::new();
    app.insert_resource(GameSession {
        kind: GameKind::BombMaze,
        level: 1,
        score: 0,
        lives: 3,
        paused: false,
        finished: false,
        won: false,
        status: String::new(),
    })
    .add_message::<PlaySfx>()
    .add_systems(Update, bm_flame_burn_powerups);
    let body = || {
        (
            Transform::default(),
            Collider {
                size: Vec2::splat(24.),
            },
        )
    };
    let fire = || {
        (
            body(),
            BMFlame {
                timer: Timer::from_seconds(0.55, TimerMode::Once),
            },
        )
    };
    let item = app
        .world_mut()
        .spawn((
            body(),
            BMPowerup {
                fresh: true,
                kind: PowerupKind::Fire,
            },
        ))
        .id();
    let flame = app.world_mut().spawn(fire()).id();
    app.update();
    app.update();
    assert!(app.world().get::<BMPowerup>(item).is_some());
    app.world_mut().despawn(flame);
    app.update();
    app.world_mut().spawn(fire());
    app.update();
    assert!(app.world().get::<BMPowerup>(item).is_none());
}
