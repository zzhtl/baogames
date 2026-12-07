use bevy::prelude::*;

use crate::common::px::{px, snap2};
use crate::common::render::UiFont;
use crate::game::model::{AgeTier, GameEntity, GameKind};
use crate::game::puzzle::PuzzleControls;
use crate::game::storybook::{self, StoryArt, collection::ActivityTool};

use super::components::*;
use super::constants::*;
use super::palette;
use super::resources::{SimonPhase, SimonStage, build_sequence};

/// 音板顺序固定为 上 / 下 / 左 / 右，和方向键一一对应。
pub const PAD_OFFSETS: [(f32, f32); 4] = [
    (0.0, PAD_OFFSET),
    (0.0, -PAD_OFFSET),
    (-PAD_OFFSET, 0.0),
    (PAD_OFFSET, 0.0),
];

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    age: AgeTier,
) {
    commands.insert_resource(PuzzleControls::default());

    let sequence = build_sequence(start_len_for(level, age), PAD_OFFSETS.len(), &mut rand::thread_rng());

    art.plaque(
        commands,
        Vec2::ZERO,
        Vec2::splat(373.0),
        Color::srgb(0.30, 0.48, 0.43),
        storybook::EDGE,
        -1.4,
    );
    for (pad, (dx, dy)) in PAD_OFFSETS.iter().copied().enumerate() {
        let center = snap2(Vec2::new(px(dx), px(dy)));
        art.plaque(
            commands,
            center,
            Vec2::splat(px(PAD_SIZE) + 3.0),
            palette::PAD_EDGE,
            storybook::EDGE,
            -0.4,
        );
        commands.spawn((
            art.rounded(Vec2::splat(px(PAD_SIZE) - 4.0), palette::PAD_DIM[pad]),
            Transform::from_translation(center.extend(0.1)),
            SimonPad { pad },
            GameEntity,
        ));
        crate::common::render::text(
            commands,
            font,
            ["↑", "↓", "←", "→"][pad],
            center,
            36.0,
            storybook::CREAM,
            GameEntity,
        );
    }
    // 中心提示随播放和输入切换，孩子可以看眼睛或手指判断轮次。
    art.plaque(
        commands,
        Vec2::ZERO,
        Vec2::splat(px(CORE_SIZE) + 3.0),
        palette::CORE,
        palette::CORE_EDGE,
        -0.3,
    );
    commands.spawn((
        art.collection
            .tool(ActivityTool::Watch, Vec2::splat(px(CORE_SIZE) - 5.0)),
        Transform::from_xyz(0.0, 0.0, 0.1),
        SimonCore,
        GameEntity,
    ));
    art.map_hud(
        commands,
        font,
        hud_root,
        GameKind::Simon,
        (SimonHud, SimonScoreHud, SimonMessage),
    );

    commands.insert_resource(SimonStage {
        sequence,
        phase: SimonPhase::Ready,
        clock: READY_TIME,
        play_index: 0,
        input_index: 0,
        lit: None,
        lit_clock: 0.0,
        round: 1,
        rounds_total: rounds_for(level),
        reverse: reverse_for(level, age),
        step_time: step_time_for(level, age),
        input_time: input_time_for(age),
        retry: false,
        failed: false,
        message: "看好顺序".to_string(),
    });
}
