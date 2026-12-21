//! 统一的暂停 / 通关 / 失败覆盖层。
//!
//! 每帧对账 `GameSession` 的状态与覆盖层实体的存在性：状态变化时销毁重建，
//! 状态不变时零开销。实体挂在相机子节点下，魂斗罗 / 超级玛丽滚屏时依然居中。
//! 八个游戏无需任何接入代码，各自只负责把结果细节写进 `session.status`。

use bevy::prelude::*;

use crate::common::constants::{ARENA_H, ARENA_W, Z_OVERLAY, Z_OVERLAY_PANEL};
use crate::common::pixel_canvas::InGameCamera;
use crate::common::theme::SCRIM;

use super::hud::hud_text;
use super::pointer;
use crate::common::render::UiFont;

use super::model::GameSession;
use super::storybook::{self, StoryArt};
use crate::common::settings::{InputAction, InputBindings};

#[derive(Component)]
pub(super) struct OverlayEntity;

/// 覆盖层应显示的内容；`None` 表示不显示。
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum OverlayKind {
    Paused,
    Won,
    Lost,
}

pub(super) fn overlay_kind(session: &GameSession) -> Option<OverlayKind> {
    if session.finished && session.kind.category() == super::model::GameCategory::Board {
        // 在棋盘旁显示归属、数子结果和再来一盘按钮，保留终局供复盘。
        None
    } else if session.finished {
        Some(if session.won {
            OverlayKind::Won
        } else {
            OverlayKind::Lost
        })
    } else if session.paused {
        Some(OverlayKind::Paused)
    } else {
        None
    }
}

/// 标题 / 副标题（游戏自己的结果细节）/ 主按钮，文案全中文统一。
pub(super) fn overlay_texts(
    kind: OverlayKind,
    status: &str,
    has_next_level: bool,
) -> (&'static str, String, &'static str) {
    match kind {
        OverlayKind::Paused => ("已暂停", String::new(), "继续"),
        OverlayKind::Won if has_next_level => ("关卡完成", status.to_string(), "下一关"),
        OverlayKind::Won => ("通关", status.to_string(), "再来一次"),
        OverlayKind::Lost => ("游戏结束", status.to_string(), "重试"),
    }
}

pub(super) fn overlay_sync(
    mut commands: Commands,
    session: Option<Res<GameSession>>,
    (font,art): (Res<UiFont>,Res<StoryArt>),
    bindings: Res<InputBindings>,
    camera_q: Query<Entity, With<InGameCamera>>,
    existing: Query<Entity, With<OverlayEntity>>,
    mut shown: Local<Option<OverlayKind>>,
) {
    let target = session.as_deref().and_then(overlay_kind);
    // Local 会跨对局残留（OnExit 只清实体不清 Local）：
    // 目标状态与记录一致且实体确实在位才能跳过，否则重建自愈。
    if target == *shown && (target.is_none() || !existing.is_empty()) {
        return;
    }
    *shown = target;
    for e in &existing {
        commands.entity(e).try_despawn();
    }
    let (Some(kind), Some(session)) = (target, session) else {
        return;
    };
    let Ok(camera) = camera_q.single() else {
        return;
    };

    let root = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, Z_OVERLAY_PANEL),
            Visibility::default(),
            OverlayEntity,
            ChildOf(camera),
        ))
        .id();
    commands.spawn((
        Sprite::from_color(SCRIM, Vec2::new(ARENA_W, ARENA_H)),
        Transform::from_xyz(0.0, 0.0, Z_OVERLAY - Z_OVERLAY_PANEL),
        ChildOf(root),
    ));
    let panel = art.plaque(
        &mut commands,
        Vec2::ZERO,
        Vec2::new(464.0, 246.0),
        storybook::CREAM,
        storybook::EDGE,
        0.0,
    );
    commands.entity(panel).insert(ChildOf(root));
    let has_next_level = session.won && session.level < session.kind.max_level();
    let (title, detail, label) = overlay_texts(kind, &session.status, has_next_level);
    if let Some(cover) = art.cover(session.kind, 58.0) {
        let cover = match (kind, session.kind) {
            (OverlayKind::Won, super::model::GameKind::Sokoban) => {
                art.tile(storybook::TileArt::Delivered, 58.0)
            }
            (OverlayKind::Won, super::model::GameKind::MazeRun) => {
                StoryArt::picture(&art.guide, Vec2::splat(58.0))
            }
            _ => cover,
        };
        commands.spawn((cover, Transform::from_xyz(0.0, 81.0, 0.4), ChildOf(root)));
    }
    let start = bindings.0[0].binding(InputAction::Start).keyboard.label();
    let hint = format!("{start} {label}    ·    Esc 回大厅");
    for (text, y, size, color) in [
        (title, 32.0, 30.0, storybook::INK),
        (detail.as_str(), -6.0, 17.0, storybook::MUTED),
        (hint.as_str(), -98.0, 14.0, storybook::MUTED),
    ] {
        if !text.is_empty() {
            hud_text(
                &mut commands,
                &font,
                root,
                text,
                Vec2::Y * y,
                size,
                color,
                (),
            );
        }
    }
    for (x, text, action) in [
        (-91.0, "回大厅", InputAction::Back),
        (91.0, label, InputAction::Start),
    ] {
        let id = pointer::button(
            &mut commands,
            &art,
            &font,
            root,
            Vec2::new(x, -56.0),
            162.0,
            text,
            action,
        );
        commands.entity(id).insert(OverlayEntity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::GameKind;

    fn session(paused: bool, finished: bool, won: bool) -> GameSession {
        GameSession {
            kind: GameKind::Tank,
            level: 1,
            score: 0,
            lives: 3,
            paused,
            finished,
            won,
            status: "细节".to_string(),
        }
    }

    #[test]
    fn kind_none_when_running() {
        assert_eq!(overlay_kind(&session(false, false, false)), None);
    }

    #[test]
    fn kind_paused() {
        assert_eq!(
            overlay_kind(&session(true, false, false)),
            Some(OverlayKind::Paused)
        );
    }

    #[test]
    fn finished_beats_paused() {
        // 结束状态优先于暂停：结束后开始键不再是“继续”
        assert_eq!(
            overlay_kind(&session(true, true, true)),
            Some(OverlayKind::Won)
        );
        assert_eq!(
            overlay_kind(&session(false, true, false)),
            Some(OverlayKind::Lost)
        );
    }

    #[test]
    fn texts_carry_status_detail() {
        let (title, detail, hint) = overlay_texts(OverlayKind::Won, "得分 123", true);
        assert_eq!(title, "关卡完成");
        assert_eq!(detail, "得分 123");
        assert!(hint.contains("下一关"));

        let (title, detail, _) = overlay_texts(OverlayKind::Paused, "得分 123", false);
        assert_eq!(title, "已暂停");
        assert!(detail.is_empty(), "暂停不显示结果细节");
    }
}
