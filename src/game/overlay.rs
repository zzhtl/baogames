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

use super::model::{GameSession, SaveData};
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

#[derive(Component)]
pub(super) struct Award {
    elapsed: f32,
}

pub(super) fn animate_awards(time: Res<Time>, mut awards: Query<(&mut Award, &mut Transform)>) {
    for (mut award, mut transform) in &mut awards {
        if award.elapsed < 0.38 {
            award.elapsed += time.delta_secs();
            let t = (award.elapsed / 0.38).clamp(0., 1.);
            let pop = (t * std::f32::consts::PI).sin();
            transform.scale = Vec3::splat(1. + pop * 0.38);
            transform.rotation = Quat::from_rotation_z(pop * 0.3);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn overlay_sync(
    mut commands: Commands,
    session: Option<Res<GameSession>>,
    (font, art): (Res<UiFont>, Res<StoryArt>),
    (islands, rush): (
        Option<Res<super::islands::Stage>>,
        Option<Res<super::rush::RushStage>>,
    ),
    bindings: Res<InputBindings>,
    save: Res<SaveData>,
    camera_q: Query<Entity, With<InGameCamera>>,
    existing: Query<Entity, With<OverlayEntity>>,
    mut shown: Local<Option<OverlayKind>>,
    time: Res<Time>,
    mut reveal: Local<f32>,
) {
    let target = session.as_deref().and_then(overlay_kind);
    // 立即保存并锁定输入，让最后一块落稳后再盖上结算面板。
    if target == Some(OverlayKind::Won)
        && session
            .as_ref()
            .is_some_and(|s| s.kind == super::model::GameKind::Blocks)
    {
        *reveal += time.delta_secs();
        if *reveal < 0.9 {
            return;
        }
    } else {
        *reveal = 0.;
    }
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
    let goals = islands
        .as_ref()
        .map(|stage| stage.goals(&session))
        .or_else(|| rush.as_ref().map(|stage| stage.goals(session.won)));
    let extra = if goals.is_some() { 48. } else { 0. };
    let panel = art.plaque(
        &mut commands,
        Vec2::ZERO,
        Vec2::new(464. + extra * 1.5, 246. + extra * 2.),
        storybook::CREAM,
        storybook::EDGE,
        0.0,
    );
    commands.entity(panel).insert(ChildOf(root));
    let has_next_level = session.won && session.level < session.kind.max_level();
    let (title, mut detail, label) = overlay_texts(kind, &session.status, has_next_level);
    let recorded = goals.map_or(0, |_| save.level_stars(&session));
    let collected = recorded.count_ones();
    if kind == OverlayKind::Paused && goals.is_some() {
        detail = format!(
            "第 {:02} 关    ·    已收集 {collected} / 3 颗星",
            session.level
        );
    }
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
        commands.spawn((
            cover,
            Transform::from_xyz(0.0, 81.0 + extra, 0.4),
            ChildOf(root),
        ));
    }
    let start = bindings.0[0].binding(InputAction::Start).keyboard.label();
    let replay = goals.is_some() && has_next_level;
    let hint = if replay {
        let reset = bindings.0[0].binding(InputAction::Reset).keyboard.label();
        format!("{start} 下一关    ·    {reset} 重玩本关    ·    Esc 回大厅")
    } else {
        format!("{start} {label}    ·    Esc 回大厅")
    };
    if let Some(goals) = goals {
        let summary = match kind {
            OverlayKind::Won => format!(
                "本局 {} 颗星    ·    本关累计 {collected} / 3 颗星",
                goals.mask.count_ones()
            ),
            OverlayKind::Paused => "金星表示已收集，绿色背景表示本局已完成".to_owned(),
            OverlayKind::Lost => format!("通关后才能记星    ·    本关已收集 {collected} / 3 颗星"),
        };
        let stars = if kind == OverlayKind::Paused {
            recorded
        } else {
            goals.mask
        };
        hud_text(
            &mut commands,
            &font,
            root,
            &summary,
            Vec2::Y * -49.,
            15.,
            storybook::MUTED,
            (),
        );
        for (i, name) in goals.names.into_iter().enumerate() {
            let x = (i as f32 - 1.) * 163.;
            let earned = goals.mask & (1 << i) != 0;
            let (paper, ink) = if earned {
                (storybook::PINE, storybook::CREAM)
            } else {
                (Color::srgb(0.91, 0.86, 0.73), storybook::MUTED)
            };
            commands.spawn((
                art.rounded(Vec2::new(151., 42.), paper),
                Transform::from_xyz(x, -5., 0.3),
                ChildOf(root),
            ));
            let mut icon = commands.spawn((
                art.challenge_star(stars, i, 29.),
                Transform::from_xyz(x - 48., -5., 0.6),
                ChildOf(root),
            ));
            if session.won && earned {
                icon.insert(Award {
                    elapsed: -0.10 * i as f32,
                });
            }
            hud_text(
                &mut commands,
                &font,
                root,
                name,
                Vec2::new(x + 14., -5.),
                17.,
                ink,
                (),
            );
        }
    }
    for (text, y, size, color) in [
        (title, 32.0 + extra, 30.0, storybook::INK),
        (detail.as_str(), -6.0 + extra, 17.0, storybook::MUTED),
        (hint.as_str(), -98.0 - extra, 14.0, storybook::MUTED),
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
    let gap = if replay { 163. } else { 91. };
    for (x, text, action) in [
        (-gap, "回大厅", InputAction::Back),
        (0., "重玩本关", InputAction::Reset),
        (gap, label, InputAction::Start),
    ] {
        if action == InputAction::Reset && !replay {
            continue;
        }
        let id = pointer::button(
            &mut commands,
            &art,
            &font,
            root,
            Vec2::new(x, -56.0 - extra),
            if replay { 151. } else { 162. },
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
