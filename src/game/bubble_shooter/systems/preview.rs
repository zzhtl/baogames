use bevy::prelude::*;

use crate::game::model::{GameKind, GameSession};

use super::super::components::{BubbleColor, LoadedBubble, NextBubbleSprite, palette};
use super::super::resources::{BubbleAssets, BubbleStage};

type Magazine<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        &'static mut BubbleColor,
        Has<LoadedBubble>,
    ),
    Or<(With<NextBubbleSprite>, With<LoadedBubble>)>,
>;

pub fn bubble_next_preview_update(
    assets: Res<BubbleAssets>,
    session: Res<GameSession>,
    stage: Res<BubbleStage>,
    mut q: Magazine,
) {
    if session.kind != GameKind::BubbleBobble {
        return;
    }
    for (mut sp, mut bc, loaded) in &mut q {
        let color = if loaded { stage.current } else { stage.next };
        if bc.0 != color {
            bc.0 = color;
            sp.color = palette(color);
            sp.image = assets.stamped[color as usize].clone();
        }
    }
}
