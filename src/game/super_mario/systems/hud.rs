use bevy::prelude::*;

use crate::common::render::set_text;
use crate::game::model::GameSession;
use crate::game::storybook::{StoryArt, collection::CollectionArt};

use super::super::components::*;
use super::super::resources::MarioStage;

pub fn mario_hud_update(
    session: Res<GameSession>,
    stage: Res<MarioStage>,
    mut hud_q: Query<(&mut Text2d, &MarioHud)>,
    player_q: Query<&MarioPlayer>,
    koopas: Query<&Koopa>,
    mut icons: Query<&mut Sprite, With<AttackIcon>>,
    art: Res<StoryArt>,
) {
    let shell = koopas.iter().find(|k| k.state == KoopaState::Carried);
    let fire = player_q.single().is_ok_and(|p| p.state == PowerState::Fire);
    for (mut t, hud) in &mut hud_q {
        match hud.kind {
            HudKind::Score => set_text(&mut t, &format!("{:06}", session.score)),
            HudKind::Coins => set_text(&mut t, &format!("{}/10", stage.coins % 10)),
            HudKind::Time => set_text(&mut t, &format!("{:03}", stage.time_left.ceil() as i32)),
            HudKind::World => set_text(&mut t, &format!("1-{}", stage.level)),
            HudKind::Lives => set_text(&mut t, &format!("x{}", session.lives.max(0))),
            HudKind::Attack => {
                let (label, icon) = if let Some(k) = shell {
                    let frame = if k.kind == KoopaKind::Green { 11 } else { 12 };
                    ("扔龟壳", CollectionArt::explorer(frame, Vec2::splat(32.0)))
                } else if fire {
                    ("长按连发", art.collection.token(17, 32.0))
                } else {
                    ("扔橡果", art.collection.token(5, 32.0))
                };
                set_text(&mut t, label);
                if let Ok(mut current) = icons.single_mut()
                    && (current.image != icon.image || current.rect != icon.rect)
                {
                    *current = icon;
                }
            }
        }
    }
}

pub fn mario_time_check(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut stage: ResMut<MarioStage>,
    mut player_q: Query<&mut MarioPlayer>,
) {
    if session.paused || session.finished {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    if player.dead_timer > 0.0 || player.finished {
        return;
    }
    if stage.time_left > 0.0 {
        stage.time_left = (stage.time_left - time.delta_secs()).max(0.0);
    } else {
        player.dead_timer = 2.2;
        player.vel = Vec2::new(0.0, 380.0);
        session.lives -= 1;
    }
}
