//! 先在相机坐标里处理界面按钮，剩下的点击才交给本局玩法。
use bevy::prelude::*;

use super::hud::hud_text;
use super::model::{GameEntity, GameKind, GameSession};
use super::overlay::{OverlayEntity, overlay_kind};
use super::storybook::{self, StoryArt};
use crate::common::pixel_canvas::{PixelCanvasConfig, cursor_world};
use crate::common::render::UiFont;
use crate::common::settings::InputAction;

#[derive(Resource, Default)]
pub(super) struct GamePointer {
    pub pos: Option<Vec2>,
    pub click: Option<Vec2>,
    pub held: Option<Vec2>,
    pub right: bool,
    pub right_held: bool,
    pub moved: bool,
    pub action: Option<InputAction>,
}

impl GamePointer {
    /// 滚屏游戏要先把角色位置换到相机坐标，鼠标附近留一点停止区。
    pub fn horizontal(&self, player: &Transform, camera: &Transform) -> Option<f32> {
        let dx = self.held?.x + camera.translation.x - player.translation.x;
        Some(if dx.abs() < 18.0 { 0.0 } else { dx.signum() })
    }
}

#[derive(Component)]
pub(super) struct Button {
    bounds: Rect,
    action: InputAction,
}

pub(super) fn sample(
    windows: Query<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    canvas: Res<PixelCanvasConfig>,
    session: Res<GameSession>,
    mut pointer: ResMut<GamePointer>,
    mut buttons: Query<(&Button, &mut Sprite, &Visibility, Has<OverlayEntity>)>,
) {
    let pos = windows
        .single()
        .ok()
        .and_then(|window| cursor_world(window, &canvas, window.cursor_position()?));
    let overlay = overlay_kind(&session).is_some();
    let mut over_button = false;
    let mut action = None;
    let clicked = mouse.just_pressed(MouseButton::Left);
    for (button, mut sprite, visibility, modal) in &mut buttons {
        if *visibility == Visibility::Hidden {
            continue;
        }
        let hover = modal == overlay && pos.is_some_and(|p| button.bounds.contains(p));
        if hover {
            over_button = true;
            if clicked {
                action = Some(button.action);
            }
        }
        let color = button_color(button.action, hover);
        if sprite.color != color {
            sprite.color = color;
        }
    }
    let pos = pos.filter(|_| !overlay && !over_button);
    *pointer = GamePointer {
        moved: pointer.pos != pos,
        pos,
        click: pos.filter(|_| clicked),
        // 从大厅或弹窗开始的按压，在松手前不传给场内角色。
        held: pos
            .filter(|_| mouse.pressed(MouseButton::Left) && (clicked || pointer.held.is_some())),
        right_held: pos.is_some()
            && mouse.pressed(MouseButton::Right)
            && (pointer.right_held || mouse.just_pressed(MouseButton::Right)),
        right: pos.is_some() && mouse.just_pressed(MouseButton::Right),
        action,
    };
}

fn button_color(action: InputAction, hover: bool) -> Color {
    match (action, hover) {
        (InputAction::Back, true) => Color::srgb(1.0, 0.87, 0.50),
        (InputAction::Back, false) => storybook::HONEY,
        (_, true) => Color::srgb(0.10, 0.49, 0.42),
        _ => storybook::PINE,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn button(
    commands: &mut Commands,
    art: &StoryArt,
    font: &UiFont,
    parent: Entity,
    center: Vec2,
    width: f32,
    label: &str,
    action: InputAction,
) -> Entity {
    let size = Vec2::new(width, 36.0);
    let id = commands
        .spawn((
            art.rounded(size, button_color(action, false)),
            Transform::from_translation(center.extend(1.5)),
            Button {
                bounds: Rect::from_center_size(center, size),
                action,
            },
            ChildOf(parent),
            GameEntity,
        ))
        .id();
    let ink = if action == InputAction::Back {
        storybook::INK
    } else {
        storybook::CREAM
    };
    hud_text(commands, font, id, label, Vec2::ZERO, 17.0, ink, ());
    id
}

pub(super) fn navigation(
    commands: &mut Commands,
    art: &StoryArt,
    font: &UiFont,
    root: Entity,
    kind: GameKind,
) {
    use GameKind::*;
    use InputAction::*;
    // 棋类和思维练习已有独立的返回按钮。
    if GameKind::BOARD.contains(&kind) || GameKind::TRAINING.contains(&kind) {
        return;
    }
    let (x, y) = match kind {
        Tank | BubbleBobble => (236.0, -244.0),
        SuperMario | Rally => (267.0, 241.0),
        kind if kind.is_adventure() => (267.0, 241.0),
        Contra => (267.0, 246.0),
        _ => (-65.0, 234.0),
    };
    let mut add = |center, width, label, action| {
        button(commands, art, font, root, center, width, label, action);
    };
    add(Vec2::new(x - 38.0, y), 70.0, "大厅", Back);
    add(Vec2::new(x + 38.0, y), 70.0, "暂停", Start);
    match kind {
        Sudoku => add(Vec2::new(-272.0, 18.0), 90.0, "重来", Reset),
        Sokoban | Sliding => {
            add(Vec2::new(305.0, 42.0), 70.0, "撤销", Secondary);
            add(Vec2::new(305.0, -6.0), 70.0, "重来", Reset);
        }
        LinkUp => add(Vec2::new(0., -237.), 78., "洗牌", Reset),
        Schulte => add(Vec2::new(305.0, 18.0), 70.0, "重排", Reset),
        _ => {}
    }
}
