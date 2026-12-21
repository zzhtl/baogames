use bevy::prelude::*;

use crate::game::model::{GameKind, GameSession};

use super::super::components::{AimDot, AimLanding, BubbleColor, FlyingBubble, palette};
use super::super::constants::*;
use super::super::grid::{aim_dir, cell_to_pos, snap_nearest_empty};
use super::super::resources::{BubbleAssets, BubbleStage};

type LandingQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Sprite, &'static mut BubbleColor),
    (With<AimLanding>, Without<AimDot>),
>;

pub fn bubble_aim_dots_update(
    time: Res<Time>,
    session: Res<GameSession>,
    stage: Res<BubbleStage>,
    assets: Res<BubbleAssets>,
    mut dots: Query<(&AimDot, &mut Transform, &mut Sprite), Without<AimLanding>>,
    mut landing: LandingQuery,
) {
    if session.kind != GameKind::BubbleBobble {
        return;
    }
    let mut path = [None; AIM_DOT_COUNT];
    let target = if stage.shot_active || session.paused || session.finished {
        None
    } else {
        preview_path(&stage, &mut path)
    };
    for (dot, mut tr, mut sprite) in &mut dots {
        if let Some(pos) = path[dot.idx] {
            tr.translation = pos.extend(tr.translation.z);
            sprite.color = palette(stage.current).with_alpha(0.92 - dot.idx as f32 * 0.036);
        } else {
            sprite.color.set_alpha(0.);
        }
    }
    if let Ok((mut transform, mut sprite, mut color)) = landing.single_mut() {
        let Some((col, row)) = target else {
            sprite.color.set_alpha(0.);
            return;
        };
        let target = cell_to_pos(col, row, stage.descend);
        transform.translation.x = target.x;
        transform.translation.y = target.y;
        let pulse = 0.92 + (time.elapsed_secs() * 7.0).sin() * 0.06;
        transform.scale = Vec3::new(pulse, pulse, 1.0);
        if color.0 != stage.current {
            color.0 = stage.current;
            sprite.image = assets.stamped[stage.current as usize].clone();
        }
        sprite.color = palette(stage.current).with_alpha(0.53);
    }
}

// 按实际固定帧率走同一条弹道，反弹、擦边和吸附都与发射时一致。
pub(super) fn preview_path(
    stage: &BubbleStage,
    dots: &mut [Option<Vec2>; AIM_DOT_COUNT],
) -> Option<(i32, i32)> {
    let dir = aim_dir(stage.aim);
    let start = Vec2::new(CANNON_X, CANNON_Y) + dir * 36.;
    let mut tr = Transform::from_translation(start.extend(0.));
    let mut fly = FlyingBubble {
        vel: dir * SHOT_SPEED,
        spin: 0.,
    };
    // 最平的允许角度仍有向上速度，留足从炮口到天花板的时间。
    let max_ticks = (PLAY_H / (SHOT_SPEED * MAX_AIM.cos()) * 60.).ceil() as usize;
    for tick in 0..max_ticks {
        if let Some(pos) = super::shot::step_flying_bubble(&mut tr, &mut fly, 1. / 60., stage) {
            return snap_nearest_empty(pos, stage.descend, &stage.grid);
        }
        if tick % 2 == 0 && tick / 2 < AIM_DOT_COUNT {
            dots[tick / 2] = Some(tr.translation.truncate());
        }
    }
    None
}
