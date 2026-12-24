use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::render::{UiFont, pixel_font};
use crate::game::model::{GameEntity, GameSession};
use crate::game::storybook;

use super::super::components::*;
use super::super::constants::*;
use super::super::geometry::aabb_overlap;
use super::super::resources::MarioControls;
use super::super::setup_actors::build_player_visual;

impl Koopa {
    pub(super) fn retract(&mut self, tr: &mut Transform) {
        if self.state == KoopaState::Walking {
            tr.translation.y -= (KOOPA_H - SHELL_H) * 0.5;
        }
        self.state = KoopaState::Shell;
        self.state_t = 5.0;
        self.vel.x = 0.0;
    }

    fn size(&self) -> Vec2 {
        if self.state == KoopaState::Walking {
            Vec2::new(KOOPA_W, KOOPA_H)
        } else {
            Vec2::new(SHELL_W, SHELL_H)
        }
    }
}

pub fn mario_koopa_ai(
    time: Res<Time>,
    session: Res<GameSession>,
    mut commands: Commands,
    player: Single<&Transform, With<MarioPlayer>>,
    mut q_koopa: Query<(Entity, &mut Koopa, &mut Transform, &mut Sprite), Without<MarioPlayer>>,
    solid_q: Query<(&Transform, &Solid), (Without<MarioPlayer>, Without<Koopa>)>,
) {
    if session.paused || session.finished {
        return;
    }
    let dt = time.delta_secs().min(0.033);
    for (e, mut k, mut tr, mut sprite) in &mut q_koopa {
        if k.dead {
            commands.entity(e).despawn();
            continue;
        }
        if k.state == KoopaState::Carried
            || (k.state == KoopaState::Walking
                && (tr.translation.x - player.translation.x).abs() > ENEMY_WAKE_DISTANCE)
        {
            continue;
        }
        k.state_t = (k.state_t - dt).max(0.0);
        if k.state == KoopaState::Shell && k.state_t == 0.0 {
            k.state = KoopaState::Walking;
            k.vel.x = -KOOPA_SPEED;
            tr.translation.y += (KOOPA_H - SHELL_H) * 0.5;
        }
        let size = k.size();

        k.vel.y -= GRAVITY * dt;
        k.vel.y = k.vel.y.max(-FALL_MAX);
        let mut pos = tr.translation.truncate();

        pos.x += k.vel.x * dt;
        let mut bumped_x = false;
        for (st, s) in &solid_q {
            let sp = st.translation.truncate();
            if aabb_overlap(pos, size, sp, s.size) {
                let dx = pos.x - sp.x;
                let push = (size.x + s.size.x) * 0.5 - dx.abs();
                if push > 0.0 {
                    if dx > 0.0 {
                        pos.x += push;
                    } else {
                        pos.x -= push;
                    }
                    bumped_x = true;
                }
            }
        }
        if bumped_x {
            k.vel.x = -k.vel.x;
        }

        let edge_check = matches!(k.state, KoopaState::Walking)
            && matches!(k.kind, KoopaKind::Red)
            && k.on_ground;
        if edge_check {
            let probe = Vec2::new(
                pos.x + k.vel.x.signum() * (size.x * 0.5 + 4.0),
                pos.y - size.y * 0.5 - 4.0,
            );
            let mut on_floor = false;
            for (st, s) in &solid_q {
                let sp = st.translation.truncate();
                if (probe.x - sp.x).abs() < s.size.x * 0.5
                    && (probe.y - sp.y).abs() < s.size.y * 0.5 + 6.0
                {
                    on_floor = true;
                    break;
                }
            }
            if !on_floor {
                k.vel.x = -k.vel.x;
            }
        }

        pos.y += k.vel.y * dt;
        let mut on_ground = false;
        for (st, s) in &solid_q {
            let sp = st.translation.truncate();
            if aabb_overlap(pos, size, sp, s.size) {
                let dy = pos.y - sp.y;
                let push = (size.y + s.size.y) * 0.5 - dy.abs();
                if push > 0.0 {
                    if dy > 0.0 {
                        pos.y += push;
                        if k.vel.y < 0.0 {
                            k.vel.y = 0.0;
                        }
                        on_ground = true;
                    } else {
                        pos.y -= push;
                        if k.vel.y > 0.0 {
                            k.vel.y = 0.0;
                        }
                    }
                }
            }
        }
        let walking = matches!(k.state, KoopaState::Walking);
        let frame = match (walking, k.kind) {
            (true, KoopaKind::Green) => 9,
            (true, KoopaKind::Red) => 10,
            (false, KoopaKind::Green) => 11,
            (false, KoopaKind::Red) => 12,
        };
        sprite.rect = Some(crate::game::storybook::collection::frame(frame, 4, 128));
        sprite.custom_size =
            Some(Vec2::splat(if walking { KOOPA_H } else { SHELL_W }) / ACTOR_SCALE);
        sprite.flip_x = k.vel.x < 0.0;
        k.on_ground = on_ground;
        tr.translation.x = pos.x;
        tr.translation.y = pos.y;

        if pos.y < FALL_DEATH_Y {
            commands.entity(e).despawn();
        }
    }
}

pub fn apply_player_damage(
    commands: &mut Commands,
    player_e: Entity,
    player: &mut MarioPlayer,
    session: &mut GameSession,
) {
    // 无敌/变身/死亡中不再受伤，防止同帧多个敌人重复扣命
    if player.invincible > 0.0 || player.transform_t > 0.0 || player.dead_timer > 0.0 {
        return;
    }
    match player.state {
        PowerState::Fire => {
            player.state = PowerState::Big;
            player.transform_t = 0.6;
            player.invincible = 1.6;
            commands.entity(player_e).despawn_related::<Children>();
            build_player_visual(commands, player_e, PowerState::Big);
        }
        PowerState::Big => {
            player.state = PowerState::Small;
            player.transform_t = 0.6;
            player.invincible = 1.6;
            commands.entity(player_e).despawn_related::<Children>();
            build_player_visual(commands, player_e, PowerState::Small);
        }
        PowerState::Small => {
            player.dead_timer = 2.2;
            player.vel = Vec2::new(0.0, 420.0);
            session.lives -= 1;
        }
    }
}

pub fn mario_player_vs_koopa(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut player_q: Query<(Entity, &mut MarioPlayer, &Transform), Without<Koopa>>,
    mut koopa_q: Query<(&mut Koopa, &mut Transform), Without<MarioPlayer>>,
    mut controls: ResMut<MarioControls>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.paused || session.finished {
        return;
    }
    let Ok((player_e, mut player, ptr)) = player_q.single_mut() else {
        return;
    };
    if player.dead_timer > 0.0 || player.finished {
        return;
    }
    let p_pos = ptr.translation.truncate();
    let p_size = player.state.size();
    let star = player.invincible > 5.0;
    let mut carrying = koopa_q.iter().any(|(k, _)| k.state == KoopaState::Carried);
    for (mut k, mut ktr) in &mut koopa_q {
        if k.dead
            || k.state == KoopaState::Carried
            || (matches!(k.state, KoopaState::SlidingShell { .. }) && k.state_t > 0.0)
        {
            continue;
        }
        let k_pos = ktr.translation.truncate();
        if !aabb_overlap(p_pos, p_size, k_pos, k.size()) {
            continue;
        }
        let p_foot = p_pos.y - p_size.y * 0.5;
        let stomping = p_foot > k_pos.y - 4.0 && player.vel.y <= 30.0;
        if star && k.state != KoopaState::Shell {
            k.dead = true;
            session.score = session.score.saturating_add(200);
            continue;
        }
        match k.state {
            KoopaState::Shell if !carrying => {
                k.state = KoopaState::Carried;
                k.vel = Vec2::ZERO;
                carrying = true;
                controls.fire_buffer_ticks = 0;
                sfx.write(PlaySfx(SfxKind::Powerup));
            }
            KoopaState::Shell | KoopaState::Carried => {}
            KoopaState::Walking | KoopaState::SlidingShell { .. } => {
                if stomping {
                    if k.state == KoopaState::Walking {
                        session.score = session.score.saturating_add(100);
                    }
                    k.retract(&mut ktr);
                    player.vel.y = STOMP_BOUNCE;
                    sfx.write(PlaySfx(SfxKind::Stomp));
                } else {
                    apply_player_damage(&mut commands, player_e, &mut player, &mut session);
                }
            }
        }
    }
}

pub fn mario_shell_kills(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut koopa_q: Query<(Entity, &mut Koopa, &Transform)>,
    mut goomba_q: Query<(&mut Goomba, &Transform)>,
    font: Res<UiFont>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.paused || session.finished {
        return;
    }
    let shells: Vec<_> = koopa_q
        .iter()
        .filter_map(|(e, k, tr)| match k.state {
            KoopaState::SlidingShell { hits } if !k.dead => {
                Some((e, tr.translation.truncate(), hits))
            }
            _ => None,
        })
        .collect();
    for (shell, pos, mut hits) in shells {
        let size = Vec2::new(SHELL_W, SHELL_H);
        let mut award = |at: Vec2| {
            hits = (hits + 1).min(5);
            let points = 200 * u32::from(hits);
            session.score = session.score.saturating_add(points);
            sfx.write(PlaySfx(SfxKind::Hit));
            commands.spawn((
                Text2d::new(format!("+{points}")),
                pixel_font(&font, 19.0),
                TextColor(storybook::CREAM),
                Text2dShadow {
                    color: storybook::INK,
                    offset: Vec2::new(1.5, -1.5),
                },
                Transform::from_translation((at + Vec2::Y * 28.0).extend(Z_COIN)),
                CoinPopup {
                    timer: 0.65,
                    vy: 220.0,
                },
                GameEntity,
            ));
        };
        for (mut g, tr) in &mut goomba_q {
            let at = tr.translation.truncate();
            if !g.dead
                && g.squashed <= 0.0
                && aabb_overlap(pos, size, at, Vec2::new(GOOMBA_W, GOOMBA_H))
            {
                g.squashed = GOOMBA_SQUASH_TIME;
                g.vel.x = 0.0;
                award(at);
            }
        }
        for (_, mut k, tr) in &mut koopa_q {
            let at = tr.translation.truncate();
            if !k.dead && k.state == KoopaState::Walking && aabb_overlap(pos, size, at, k.size()) {
                k.dead = true;
                award(at);
            }
        }
        if let Ok((_, mut k, _)) = koopa_q.get_mut(shell) {
            k.state = KoopaState::SlidingShell { hits };
        }
    }
}
