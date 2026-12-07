//! 共享 HUD 原语。
//!
//! 每局开始时 `setup_game` 在相机下挂一个 HUD 根实体，并把它传给各游戏的
//! `setup_stage`；HUD 元素统一作为它的子节点：相机空间坐标 = 静止相机游戏的
//! 世界坐标，而魂斗罗 / 超级玛丽滚屏时 HUD 自动跟随，无需手工同步。

use bevy::prelude::*;

use bevy::sprite::Anchor;
use bevy::text::FontHinting;

use crate::common::px::snap2;
use crate::common::render::{UiFont, pixel_font};

use super::model::GameEntity;

/// 在 HUD 根下放一段文本；`extra` 用于挂各游戏自己的更新 marker。
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_text(
    commands: &mut Commands,
    font: &UiFont,
    root: Entity,
    value: &str,
    pos: Vec2,
    size: f32,
    color: Color,
    extra: impl Bundle,
) -> Entity {
    commands
        .spawn((
            Text2d::new(value),
            pixel_font(font, size),
            FontHinting::Enabled,
            TextColor(color),
            Transform::from_translation(snap2(pos).extend(1.0)),
            GameEntity,
            ChildOf(root),
            extra,
        ))
        .id()
}

/// 带锚点的 HUD 文本：左对齐的标签列 / 右对齐的数值列靠它才真的对齐。
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_text_anchored(
    commands: &mut Commands,
    font: &UiFont,
    root: Entity,
    value: &str,
    pos: Vec2,
    size: f32,
    color: Color,
    anchor: Anchor,
    extra: impl Bundle,
) -> Entity {
    commands
        .spawn((
            Text2d::new(value),
            pixel_font(font, size),
            FontHinting::Enabled,
            anchor,
            TextColor(color),
            Transform::from_translation(snap2(pos).extend(1.0)),
            GameEntity,
            ChildOf(root),
            extra,
        ))
        .id()
}
