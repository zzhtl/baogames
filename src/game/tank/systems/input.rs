use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};
use crate::game::model::{GameKind, GameSession};
use crate::game::pointer::GamePointer;

use super::super::components::*;
use super::super::constants::{PLAY_OFFSET_X, PLAY_OFFSET_Y, PLAY_SIZE, TANK_SIZE, TURN_WINDOW};
use super::super::geometry::{play_max, play_min, try_turn_at_lane};
use super::super::resources::{TankControls, TankStage};
use super::super::setup::{spawn_bullet, spawn_muzzle_flash};

pub fn tank_sample_input(
    tanks: Query<(&PlayerTankFC, &Transform)>,
    pointer: Res<GamePointer>,
    actions: Res<ActionState>,
    session: Res<GameSession>,
    mut controls: ResMut<TankControls>,
) {
    if session.kind != GameKind::Tank || session.paused || session.finished {
        controls.clear();
        return;
    }
    let field = Rect::from_center_size(
        Vec2::new(PLAY_OFFSET_X, PLAY_OFFSET_Y),
        Vec2::splat(PLAY_SIZE),
    );
    for player in PlayerSlot::ALL {
        if player == PlayerSlot::One
            && let Some(target) = pointer.held.filter(|&p| field.contains(p))
            && let Some((_, tank)) = tanks.iter().find(|(p, _)| p.id == 0)
        {
            let delta = target - tank.translation.truncate();
            controls.set(
                player,
                if delta.length() < 10.0 {
                    Vec2::ZERO
                } else {
                    delta
                },
                true,
            );
            continue;
        }
        controls.set(
            player,
            actions.movement(player),
            actions.pressed(player, InputAction::Primary),
        );
    }
}

pub fn tank_player_input(
    mut commands: Commands,
    time: Res<Time>,
    controls: Res<TankControls>,
    session: Res<GameSession>,
    mut stage: ResMut<TankStage>,
    mut tanks: Query<
        (
            Entity,
            &PlayerTankFC,
            &mut Transform,
            &mut TankDir,
            &mut TankFC,
        ),
        Without<EnemyTankFC>,
    >,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::Tank || session.paused || session.finished {
        return;
    }
    let delta = time.delta_secs();
    if stage.p1_respawn > 0.0 {
        stage.p1_respawn = (stage.p1_respawn - delta).max(0.0);
    }
    if stage.p2_respawn > 0.0 {
        stage.p2_respawn = (stage.p2_respawn - delta).max(0.0);
    }

    for (entity, player, mut tf, mut dir, mut tank) in &mut tanks {
        let movement = controls.movement(player.id);
        tank.fire_cd_left = (tank.fire_cd_left - delta).max(0.0);
        if tank.shield_left > 0.0 {
            tank.shield_left = (tank.shield_left - delta).max(0.0);
        }

        if let Some(want) = TankDir::from_input(movement) {
            if want != *dir && try_turn_at_lane(&mut tf.translation, *dir, want, TURN_WINDOW) {
                *dir = want;
                tf.rotation = Quat::from_rotation_z(want.rotation());
            }
        }

        if controls.fire_held(player.id)
            && tank.fire_cd_left <= 0.0
            && tank.bullets_alive < tank.max_bullets
        {
            let muzzle = tf.translation.truncate() + dir.vec() * (TANK_SIZE * 0.5 + 2.0);
            // 只有炮口仍在场地内才允许射击，避免朝边界外开火立即销毁导致体感"打不出子弹"
            let pmin = play_min();
            let pmax = play_max();
            let in_field =
                muzzle.x > pmin.x && muzzle.x < pmax.x && muzzle.y > pmin.y && muzzle.y < pmax.y;
            if in_field {
                spawn_bullet(
                    &mut commands,
                    muzzle,
                    *dir,
                    tank.bullet_speed,
                    TankSide::Player,
                    1,
                    entity,
                );
                spawn_muzzle_flash(&mut commands, muzzle, *dir);
                sfx.write(PlaySfx(SfxKind::Shoot));
                tank.bullets_alive += 1;
                tank.fire_cd_left = tank.fire_cd;
            }
        }
    }
}
