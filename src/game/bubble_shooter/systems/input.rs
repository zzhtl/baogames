use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::game::model::{GameKind, GameSession};
use crate::game::pointer::GamePointer;

use super::super::components::*;
use super::super::constants::*;
use super::super::grid::aim_dir;
use super::super::resources::{BubbleAssets, BubbleControls, BubbleStage};
use super::super::setup::spawn_flying_bubble;

pub fn bubble_sample_input(
    pointer: Res<GamePointer>,
    actions: Res<ActionState>,
    session: Res<GameSession>,
    mut controls: ResMut<BubbleControls>,
) {
    if session.kind != GameKind::BubbleBobble || session.paused || session.finished {
        controls.clear();
        return;
    }
    controls.sample(&actions);
    let preview = Rect::from_center_size(
        Vec2::new(PREVIEW_X, PREVIEW_Y),
        Vec2::new(PREVIEW_W, PREVIEW_H),
    );
    controls.swap |= pointer.right || pointer.click.is_some_and(|pos| preview.contains(pos));
    if (pointer.moved || pointer.click.is_some())
        && let Some(pos) = pointer.pos
        && (PLAY_LEFT..=PLAY_RIGHT).contains(&pos.x)
        && (CANNON_Y..=PLAY_TOP).contains(&pos.y)
    {
        controls.aim_at(pos, pointer.click.is_some());
    }
}

pub fn bubble_player_input(
    mut commands: Commands,
    time: Res<Time>,
    mut controls: ResMut<BubbleControls>,
    session: Res<GameSession>,
    assets: Res<BubbleAssets>,
    mut stage: ResMut<BubbleStage>,
    mut barrel_q: Query<&mut Transform, (With<CannonBarrel>, Without<LoadedBubble>)>,
    mut loaded_q: Query<
        (Entity, &mut Transform),
        (With<LoadedBubble>, Without<CannonBarrel>),
    >,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::BubbleBobble || session.paused || session.finished {
        return;
    }
    let dt = time.delta_secs();
    if stage.message_clock > 0.0 {
        stage.message_clock = (stage.message_clock - dt).max(0.0);
    }
    if stage.flash_clock > 0.0 {
        stage.flash_clock = (stage.flash_clock - dt).max(0.0);
    }
    if stage.recoil_clock > 0.0 {
        stage.recoil_clock = (stage.recoil_clock - dt).max(0.0);
    }
    let mut aim = controls.mouse_aim.take().unwrap_or(stage.aim);
    aim += controls.aim_axis() * AIM_SPEED * dt;
    aim = aim.clamp(-MAX_AIM, MAX_AIM);
    stage.aim = aim;

    let dir = aim_dir(aim);
    if let Ok(mut t) = barrel_q.single_mut() {
        let recoil = (stage.recoil_clock / 0.1).clamp(0.0, 1.0) * 6.0;
        let center = Vec2::new(CANNON_X, CANNON_Y) + dir * (22.0 - recoil);
        t.translation.x = center.x;
        t.translation.y = center.y;
        t.rotation = Quat::from_rotation_z(-aim);
    }
    // 装填的泡泡只随炮口平移；本体不旋转，让高光始终在左上，像稳定的球。
    let loaded_pos = Vec2::new(CANNON_X, CANNON_Y) + dir * 6.0;
    for (_e, mut t) in &mut loaded_q {
        t.translation.x = loaded_pos.x;
        t.translation.y = loaded_pos.y;
    }

    if std::mem::take(&mut controls.swap) && !stage.shot_active && stage.current != stage.next {
        let stage = &mut *stage;
        std::mem::swap(&mut stage.current, &mut stage.next);
        sfx.write(PlaySfx(SfxKind::Flip));
    }
    // 发射
    let shoot = controls.take_fire(!stage.shot_active);
    if shoot {
        let muzzle = Vec2::new(CANNON_X, CANNON_Y) + dir * 36.0;
        spawn_flying_bubble(
            &mut commands,
            &assets,
            muzzle,
            dir * SHOT_SPEED,
            stage.current,
        );
        // 销毁炮口处的装填实体（连同子高光一起递归销毁）
        for (e, _t) in &loaded_q {
            commands.entity(e).despawn();
        }
        stage.shot_active = true;
        stage.recoil_clock = 0.1;
        sfx.write(PlaySfx(SfxKind::Place));
    }
}
