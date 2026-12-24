use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::game::model::GameSession;

use super::super::components::{Coin, CoinPopup, MarioPlayer};
use super::super::geometry::aabb_overlap;
use super::super::resources::MarioStage;

pub(super) fn collect_coin(
    stage: &mut MarioStage,
    session: &mut GameSession,
    sfx: &mut MessageWriter<PlaySfx>,
) {
    stage.coins += 1;
    session.score = session.score.saturating_add(200);
    if stage.coins.is_multiple_of(10) {
        session.lives += 1;
        sfx.write(PlaySfx(SfxKind::Powerup));
    } else {
        sfx.write(PlaySfx(SfxKind::Coin));
    }
}

pub fn mario_collect_coins(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut stage: ResMut<MarioStage>,
    player: Single<(&MarioPlayer, &Transform)>,
    coins: Query<(Entity, &Transform), With<Coin>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let (p, tr) = *player;
    if session.paused || session.finished || p.dead_timer > 0.0 || p.finished {
        return;
    }
    for (e, coin) in &coins {
        if aabb_overlap(
            tr.translation.truncate(),
            p.state.size(),
            coin.translation.truncate(),
            Vec2::new(19.0, 25.0),
        ) {
            collect_coin(&mut stage, &mut session, &mut sfx);
            commands.entity(e).remove::<Coin>().insert(CoinPopup {
                timer: 0.3,
                vy: 185.0,
            });
        }
    }
}

pub fn mario_coin_popup(
    time: Res<Time>,
    session: Res<GameSession>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut CoinPopup)>,
) {
    if session.paused {
        return;
    }
    let dt = time.delta_secs();
    for (e, mut tr, mut c) in &mut q {
        c.timer -= dt;
        c.vy -= 600.0 * dt;
        tr.translation.y += c.vy * dt;
        if c.timer <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}
