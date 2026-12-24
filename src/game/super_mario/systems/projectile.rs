use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::collide::{Solid as Collider, resolve};
use crate::game::model::{GameEntity, GameSession};
use crate::game::storybook::StoryArt;

use super::super::components::*;
use super::super::constants::*;
use super::super::geometry::aabb_overlap;
use super::super::resources::MarioControls;

/// 拾取结算后再投掷。抱着壳时只响应下一次按下，按住跑步或连发不会误扔。
pub fn mario_throw(
    mut commands: Commands,
    session: Res<GameSession>,
    mut controls: ResMut<MarioControls>,
    mut player_q: Query<(&mut MarioPlayer, &Transform), Without<Koopa>>,
    mut koopa_q: Query<(Entity, &mut Koopa, &mut Transform)>,
    art: Res<StoryArt>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.paused || session.finished {
        return;
    }
    let Ok((mut player, tr)) = player_q.single_mut() else {
        return;
    };
    let shell = koopa_q
        .iter_mut()
        .find(|(_, k, _)| k.state == KoopaState::Carried);
    if player.dead_timer > 0.0 || player.finished {
        if let Some((e, _, _)) = shell {
            commands.entity(e).despawn();
        }
        return;
    }

    let dir = if player.facing == Facing::Right {
        1.0
    } else {
        -1.0
    };
    let center = tr.translation.truncate();
    let pressed = controls.fire_buffer_ticks > 0;
    if let Some((_, mut k, mut shell_tr)) = shell {
        if pressed {
            // 从身体中心起步，避免贴墙时把壳生成在墙内。短暂保护只对这只壳生效。
            shell_tr.translation = center.extend(Z_ENEMY);
            k.state = KoopaState::SlidingShell { hits: 0 };
            k.state_t = 0.35;
            k.vel = Vec2::new(SHELL_SPEED * dir, 105.0);
            controls.fire_buffer_ticks = 0;
            player.fire_cd = FIRE_CD;
            sfx.write(PlaySfx(SfxKind::Shoot));
        } else {
            shell_tr.translation = (center + Vec2::X * dir * 20.0).extend(Z_FIREBALL);
        }
        return;
    }

    let fire = player.state == PowerState::Fire;
    if player.fire_cd > 0.0 || !(pressed || fire && controls.fire_held) {
        controls.fire_buffer_ticks = controls.fire_buffer_ticks.saturating_sub(1);
        return;
    }

    let (sprite, shot) = if fire {
        // 图集里的火焰下方有两根木柴，飞行时只取火苗。
        let mut flame = art.collection.token(17, 25.0);
        if let Some(rect) = &mut flame.rect {
            rect.max.y -= 30.0;
        }
        (
            flame,
            Projectile {
                kind: ProjectileKind::Fire,
                vel: Vec2::new(FIREBALL_SPEED * dir, -120.0),
                life: FIREBALL_LIFE,
            },
        )
    } else {
        (
            art.collection.token(5, 22.0),
            Projectile {
                kind: ProjectileKind::Acorn,
                vel: Vec2::new(ACORN_SPEED * dir, 125.0),
                life: 0.85,
            },
        )
    };
    let muzzle = center + Vec2::new(dir * 7.0, 2.0);
    commands.spawn((
        sprite,
        Transform::from_translation(muzzle.extend(Z_FIREBALL)),
        shot,
        GameEntity,
    ));
    player.fire_cd = if fire { FIRE_CD } else { ACORN_CD };
    controls.fire_buffer_ticks = 0;
    sfx.write(PlaySfx(SfxKind::Shoot));
}

type WithoutShotOrKoopa = (Without<Projectile>, Without<Koopa>);

pub fn mario_projectile_update(
    time: Res<Time>,
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut shots: Query<(Entity, &mut Projectile, &mut Transform)>,
    solids: Query<(&Transform, &Solid), WithoutShotOrKoopa>,
    mut goombas: Query<(&mut Goomba, &Transform), WithoutShotOrKoopa>,
    mut koopas: Query<(&mut Koopa, &mut Transform), Without<Projectile>>,
) {
    if session.paused || session.finished || shots.is_empty() {
        return;
    }
    let dt = time.delta_secs().min(0.033);
    let size = Vec2::splat(PROJECTILE_SIZE);
    let terrain: Vec<_> = solids
        .iter()
        .map(|(tr, s)| Collider::fixed(tr.translation.truncate(), s.size))
        .collect();
    for (e, mut shot, mut tr) in &mut shots {
        shot.life -= dt;
        shot.vel.y = (shot.vel.y - GRAVITY * 0.6 * dt).max(-FALL_MAX);
        let hit = resolve(tr.translation.truncate(), size, shot.vel, dt, &terrain);
        if shot.life <= 0.0 || hit.hit_wall || hit.ceiling.is_some() || hit.pos.y < FALL_DEATH_Y {
            commands.entity(e).despawn();
            continue;
        }
        let fire = shot.kind == ProjectileKind::Fire;
        if hit.on_ground {
            shot.vel.y = if fire { FIREBALL_BOUNCE } else { 165.0 };
        }
        tr.translation = hit.pos.extend(Z_FIREBALL);
        if fire {
            tr.rotation = Quat::from_rotation_z(shot.vel.to_angle() - std::f32::consts::FRAC_PI_2);
        } else {
            tr.rotate_z(-shot.vel.x.signum() * 10.0 * dt);
        }

        if let Some((mut g, _)) = goombas.iter_mut().find(|(g, gt)| {
            !g.dead
                && g.squashed <= 0.0
                && aabb_overlap(
                    hit.pos,
                    size,
                    gt.translation.truncate(),
                    Vec2::new(GOOMBA_W, GOOMBA_H),
                )
        }) {
            g.squashed = GOOMBA_SQUASH_TIME;
            g.vel.x = 0.0;
            session.score = session.score.saturating_add(200);
            commands.entity(e).despawn();
            continue;
        }
        for (mut k, mut kt) in &mut koopas {
            if !k.dead
                && k.state == KoopaState::Walking
                && aabb_overlap(
                    hit.pos,
                    size,
                    kt.translation.truncate(),
                    Vec2::new(KOOPA_W, KOOPA_H),
                )
            {
                if fire {
                    k.dead = true;
                    session.score = session.score.saturating_add(200);
                } else {
                    k.retract(&mut kt);
                }
                commands.entity(e).despawn();
                break;
            }
        }
    }
}
