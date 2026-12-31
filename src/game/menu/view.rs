//! 大厅独立渲染到窗口；游戏仍使用原来的低分辨率像素画布。
use bevy::camera::{ScalingMode, visibility::RenderLayers};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::TextBounds;
use bevy::window::{CursorIcon, SystemCursorIcon};

use super::super::model::{
    BoardMode, Difficulty, GameCategory, GameKind, GoSize, MenuEntity, SaveData,
};
use super::{CaptureDevice, LibraryFocus, MenuPage, MenuUiState};
use crate::common::settings::{InputAction, PlayerSlot};
use crate::game::storybook::{self, StoryArt};

const BG: Color = Color::srgb(0.035, 0.055, 0.075);
const PANEL: Color = Color::srgb(0.065, 0.092, 0.12);
const RAISED: Color = Color::srgb(0.09, 0.13, 0.16);
const LINE: Color = Color::srgb(0.15, 0.20, 0.24);
const INK: Color = Color::srgb(0.92, 0.95, 0.95);
const MUTED: Color = Color::srgb(0.55, 0.65, 0.69);
const MINT: Color = Color::srgb(0.49, 0.91, 0.76);
const GOLD: Color = Color::srgb(0.98, 0.77, 0.43);

pub(super) const CARD_SIZE: Vec2 = Vec2::new(364.0, 82.0);
pub(super) fn card_origin(slot: usize) -> Vec2 {
    Vec2::new(
        48.0 + (slot % 2) as f32 * 380.0,
        252.0 + (slot / 2) as f32 * 96.0,
    )
}

#[derive(Component)]
pub(in crate::game) struct MenuCamera;

#[derive(Resource)]
pub(in crate::game) struct MenuArt {
    font: Handle<Font>,
    story: StoryArt,
}

impl FromWorld for MenuArt {
    fn from_world(world: &mut World) -> Self {
        Self {
            font: world.resource::<crate::common::render::UiFont>().0.clone(),
            story: world.resource::<StoryArt>().clone(),
        }
    }
}

pub(super) fn setup_camera(commands: &mut Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 2,
            clear_color: ClearColorConfig::Custom(BG),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 1280.0,
                min_height: 720.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        Msaa::Off,
        RenderLayers::layer(2),
        MenuCamera,
    ));
}

pub(in crate::game) fn reset_cursor(mut commands: Commands, windows: Query<Entity, With<Window>>) {
    for entity in &windows {
        commands
            .entity(entity)
            .insert(CursorIcon::System(SystemCursorIcon::Default));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuTarget {
    Game(GameKind),
    Category(GameCategory),
    Album,
    Settings,
    Launch,
    Stage(i8),
    Age,
    BoardMode(BoardMode),
    Difficulty(Difficulty),
    GoSize(GoSize),
    Setting(usize, i8),
    Back,
    Binding(usize, CaptureDevice),
    Player,
    Page(i8),
}

#[derive(Component)]
struct HitTarget {
    target: MenuTarget,
    bounds: Rect,
    base: Color,
}

#[derive(Resource, Default)]
pub(in crate::game) struct MenuPointer {
    pub(super) clicked: Option<MenuTarget>,
}

#[derive(SystemParam)]
pub(in crate::game) struct PointerInput<'w, 's> {
    buttons: Res<'w, ButtonInput<MouseButton>>,
    windows: Query<'w, 's, (Entity, &'static Window)>,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<MenuCamera>>,
    targets: Query<'w, 's, (&'static HitTarget, &'static mut Sprite)>,
}

pub(in crate::game) fn menu_pointer(
    mut commands: Commands,
    mut input: PointerInput,
    mut pointer: ResMut<MenuPointer>,
    time: Res<Time>,
    ui: Res<MenuUiState>,
) {
    pointer.clicked = None;
    let Ok((entity, window)) = input.windows.single() else {
        return;
    };
    let position = window.cursor_position().and_then(|cursor| {
        let (camera, transform) = input.cameras.single().ok()?;
        let world = camera.viewport_to_world_2d(transform, cursor).ok()?;
        Some(Vec2::new(world.x + 640.0, 360.0 - world.y))
    });
    let mut hovered = false;
    let mut hit_area = f32::INFINITY;
    for (target, mut sprite) in &mut input.targets {
        let active = ui.capture.is_none() || target.target == MenuTarget::Back;
        let over = active && position.is_some_and(|p| target.bounds.contains(p));
        let color = if over {
            target.base.mix(
                &Color::WHITE,
                if input.buttons.pressed(MouseButton::Left) {
                    0.06
                } else {
                    0.15
                },
            )
        } else {
            target.base
        };
        sprite.color = sprite
            .color
            .mix(&color, (time.delta_secs() * 18.0).min(1.0));
        if over {
            hovered = true;
            // 行背景和行内按钮可以重叠；优先命中面积更小的按钮。
            let area = target.bounds.width() * target.bounds.height();
            if input.buttons.just_pressed(MouseButton::Left) && area < hit_area {
                pointer.clicked = Some(target.target);
                hit_area = area;
            }
        }
    }
    commands
        .entity(entity)
        .insert(CursorIcon::System(if hovered {
            SystemCursorIcon::Pointer
        } else {
            SystemCursorIcon::Default
        }));
}

pub(super) struct View<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    art: &'a MenuArt,
    surface_depth: f32,
    library: bool,
}

impl View<'_, '_, '_> {
    pub(super) fn block(&mut self, center: Vec2, size: Vec2, color: Color, z: f32) {
        self.commands.spawn((
            Sprite::from_color(color, size),
            Transform::from_xyz(center.x - 640.0, 360.0 - center.y, z),
            RenderLayers::layer(2),
            MenuEntity,
        ));
    }

    fn picture(&mut self, sprite: Sprite, center: Vec2, z: f32) {
        self.commands.spawn((
            sprite,
            Transform::from_xyz(center.x - 640.0, 360.0 - center.y, z),
            RenderLayers::layer(2),
            MenuEntity,
        ));
    }

    pub(super) fn sticker(&mut self, kind: GameKind, center: Vec2, size: f32) -> bool {
        if let Some(sprite) = self.art.story.cover(kind, size) {
            self.picture(sprite, center, 4.2);
            true
        } else {
            false
        }
    }

    fn rounded(&mut self, origin: Vec2, size: Vec2, color: Color, z: f32) -> Entity {
        self.commands
            .spawn((
                self.art.story.rounded(size, color),
                Transform::from_xyz(
                    origin.x + size.x * 0.5 - 640.0,
                    360.0 - origin.y - size.y * 0.5,
                    z,
                ),
                RenderLayers::layer(2),
                MenuEntity,
            ))
            .id()
    }

    fn surface(
        &mut self,
        origin: Vec2,
        size: Vec2,
        fill: Color,
        border: Color,
        target: Option<MenuTarget>,
    ) {
        // 子面板按绘制顺序叠放，避免同一深度的背景遮住按钮。
        self.surface_depth += 0.02;
        let z = self.surface_depth;
        self.rounded(origin, size, border, z);
        let entity = self.rounded(origin + Vec2::ONE, size - Vec2::splat(2.0), fill, z + 0.01);
        if let Some(target) = target {
            self.commands.entity(entity).insert(HitTarget {
                target,
                bounds: Rect::from_corners(origin, origin + size),
                base: fill,
            });
        }
    }

    pub(super) fn label(&mut self, value: &str, x: f32, y: f32, size: f32, color: Color) {
        self.commands.spawn((
            Text2d::new(value),
            TextFont::from_font_size(size).with_font(self.art.font.clone()),
            TextColor(color),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(x - 640.0, 360.0 - y, 10.0),
            RenderLayers::layer(2),
            MenuEntity,
        ));
    }

    fn paragraph(&mut self, value: &str, x: f32, y: f32, width: f32) {
        self.commands.spawn((
            Text2d::new(value),
            TextFont::from_font_size(17.0).with_font(self.art.font.clone()),
            TextColor(if self.library {
                storybook::MUTED
            } else {
                MUTED
            }),
            TextBounds {
                width: Some(width),
                height: None,
            },
            Anchor::TOP_LEFT,
            Transform::from_xyz(x - 640.0, 360.0 - y, 10.0),
            RenderLayers::layer(2),
            MenuEntity,
        ));
    }

    fn button(&mut self, label: &str, origin: Vec2, size: Vec2, target: MenuTarget, primary: bool) {
        let paper = self.library
            && matches!(
                target,
                MenuTarget::BoardMode(_)
                    | MenuTarget::Difficulty(_)
                    | MenuTarget::GoSize(_)
                    | MenuTarget::Settings
                    | MenuTarget::Album
                    | MenuTarget::Page(_)
                    | MenuTarget::Launch
            );
        let (fill, edge, ink) = match (paper, primary) {
            (true, true) => (storybook::PINE, storybook::INK, storybook::CREAM),
            (true, false) => (
                Color::srgb(0.94, 0.88, 0.73),
                Color::srgb(0.79, 0.70, 0.52),
                storybook::INK,
            ),
            (false, true) => (MINT, MINT, BG),
            (false, false) => (RAISED, LINE, INK),
        };
        self.surface(origin, size, fill, edge, Some(target));
        self.label(label, origin.x + 18.0, origin.y + size.y * 0.5, 18.0, ink);
    }
}

fn key(save: &SaveData, action: InputAction) -> &'static str {
    save.settings.bindings[PlayerSlot::One.index()]
        .binding(action)
        .keyboard
        .label()
}

fn start_key(save: &SaveData) -> String {
    let bound = key(save, InputAction::Start);
    if bound == "Enter" {
        bound.to_string()
    } else {
        format!("{bound} / Enter")
    }
}

// 最后一页只有堆积木，用封面的五块积木示范同一模型的三个投影。
fn block_example(view: &mut View) {
    view.surface(
        Vec2::new(48., 353.),
        Vec2::new(728., 254.),
        Color::srgb(0.99, 0.97, 0.89),
        storybook::EDGE,
        None,
    );
    view.label("同一堆积木，从三个方向看", 75., 389., 22., storybook::INK);
    view.sticker(GameKind::Blocks, Vec2::new(145., 486.), 137.);
    view.label("5 块积木", 110., 572., 17., storybook::MUTED);
    for (i, (name, cols, rows, bits)) in [
        ("俯视", 2, 2, 0b11_10),
        ("正面", 2, 3, 0b11_10_10),
        ("右侧", 2, 3, 0b11_01_01),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 339. + i as f32 * 162.;
        for cell in 0..cols * rows {
            let pos = Vec2::new(
                x + (cell % cols) as f32 * 43. - 42.,
                486. + (cell / cols) as f32 * 43. - rows as f32 * 21.5,
            );
            let ink = if bits & (1 << cell) != 0 {
                Color::srgb(0.12, 0.34, 0.49)
            } else {
                Color::srgb(0.78, 0.87, 0.88)
            };
            view.rounded(pos, Vec2::splat(40.), ink, 4.);
        }
        view.label(name, x - 17., 572., 17., storybook::INK);
    }
}

fn build_library(view: &mut View, save: &SaveData, selected: GameKind, ui: &MenuUiState) {
    let (title, help) = match ui.category {
        GameCategory::Classic => ("经典游戏", "选一张卡带，挑好关卡就能出发。"),
        GameCategory::Puzzle => ("益智游戏", "选好游戏，可以在右边切换年龄档。"),
        GameCategory::Board => ("选一盘棋", "点棋盘选玩法，也可以跟着小熊猫学。"),
    };
    view.rounded(
        Vec2::new(29.0, 103.0),
        Vec2::new(766.0, 526.0),
        storybook::CREAM.with_alpha(0.96),
        0.4,
    );
    view.label(title, 48.0, 138.0, 31.0, storybook::INK);
    view.label(help, 48.0, 177.0, 16.0, storybook::MUTED);
    for (i, category) in GameCategory::ALL.into_iter().enumerate() {
        let on = ui.category == category;
        let origin = Vec2::new(48.0 + i as f32 * 118.0, 200.0);
        let (fill, edge, ink) = if on {
            (
                storybook::PINE,
                if ui.library_focus == LibraryFocus::Tabs {
                    GOLD
                } else {
                    storybook::INK
                },
                storybook::CREAM,
            )
        } else {
            (
                Color::srgb(0.93, 0.87, 0.73),
                Color::srgb(0.85, 0.77, 0.59),
                storybook::MUTED,
            )
        };
        view.surface(
            origin,
            Vec2::new(110.0, 36.0),
            fill,
            edge,
            Some(MenuTarget::Category(category)),
        );
        view.label(
            &format!("{}  /  {:02}", category.label(), category.games().len()),
            origin.x + 12.0,
            218.0,
            16.0,
            ink,
        );
    }
    view.label("Tab 切换分类", 650.0, 218.0, 14.0, storybook::MUTED);
    let games = ui.category.games();
    let page = games.iter().position(|k| *k == selected).unwrap_or(0) / super::GAMES_PER_PAGE;
    let pages = games.len().div_ceil(super::GAMES_PER_PAGE);
    if pages > 1 {
        view.button(
            "‹",
            Vec2::new(410.0, 200.0),
            Vec2::new(44.0, 36.0),
            MenuTarget::Page(-1),
            false,
        );
        view.label(
            &format!("{} / {} 页", page + 1, pages),
            476.0,
            218.0,
            16.0,
            storybook::PINE,
        );
        view.button(
            "›",
            Vec2::new(566.0, 200.0),
            Vec2::new(44.0, 36.0),
            MenuTarget::Page(1),
            false,
        );
    }
    for (slot, kind) in games.iter().copied().skip(page * super::GAMES_PER_PAGE).take(super::GAMES_PER_PAGE).enumerate() {
        let pos = card_origin(slot);
        let on = kind == selected;
        view.surface(
            pos,
            CARD_SIZE,
            if on {
                Color::srgb(0.82, 0.91, 0.79)
            } else {
                Color::srgb(1.0, 0.98, 0.91)
            },
            if on {
                storybook::PINE
            } else {
                Color::srgb(0.80, 0.72, 0.54)
            },
            Some(MenuTarget::Game(kind)),
        );
        view.sticker(kind, pos + Vec2::new(49.0, 40.0), 67.0);
        view.label(
            kind.short_title(),
            pos.x + 97.0,
            pos.y + 26.0,
            22.0,
            storybook::INK,
        );
        let unlocked = save.unlocked_levels[kind.index()].min(kind.max_level());
        let caption = match kind {
            GameKind::Xiangqi => "让车马配合，将住黑将".into(),
            GameKind::Go => "围住棋子，守住自己的地盘".into(),
            GameKind::Junqi => "沿铁路前进，取到军旗".into(),
            GameKind::Chess => "保护国王，调动棋子".into(),
            GameKind::ChineseCheckers => "借珠子搭桥，跳进对面的家".into(),
            GameKind::Reversi => "夹住一串，把棋子翻过来".into(),
            _ => format!("已解锁 {unlocked} / {} 关", kind.max_level()),
        };
        view.label(&caption, pos.x + 97.0, pos.y + 55.0, 15.0, storybook::MUTED);
        if ui.category != GameCategory::Board {
            for index in 0..kind.max_level() {
                let color = if save.stars[kind.index()][index as usize] == 7 {
                    Color::srgb(0.94, 0.56, 0.08)
                } else if index < unlocked {
                    storybook::PINE
                } else {
                    Color::srgb(0.83, 0.79, 0.65)
                };
                if kind == GameKind::Journey {
                    view.rounded(
                        pos + Vec2::new(
                            225. + 10. * f32::from(index % 12),
                            41. + 9. * f32::from(index / 12),
                        ),
                        Vec2::splat(7.),
                        color,
                        3.,
                    );
                    continue;
                }
                let y = if kind.max_level() > 10 {
                    45.0 + 12.0 * f32::from(index / 10)
                } else {
                    51.0
                };
                view.rounded(
                    pos + Vec2::new(225.0 + 12.0 * f32::from(index % 10), y),
                    Vec2::splat(9.0),
                    color,
                    3.0,
                );
            }
        }
        if on {
            view.rounded(
                pos + Vec2::new(280.0, 11.0),
                Vec2::new(62.0, 26.0),
                storybook::PINE,
                3.0,
            );
            view.label("已选", pos.x + 296.0, pos.y + 24.0, 15.0, storybook::CREAM);
        }
    }
    if selected == GameKind::Blocks && games.len() - page * super::GAMES_PER_PAGE == 1 {
        block_example(view);
    }
    view.surface(
        Vec2::new(824.0, 112.0),
        Vec2::new(408.0, 510.0),
        storybook::CREAM,
        storybook::EDGE,
        None,
    );
    view.rounded(
        Vec2::new(844.0, 132.0),
        Vec2::new(368.0, 124.0),
        storybook::EDGE,
        3.0,
    );
    view.picture(
        view.art.story.scene(selected, Vec2::new(356.0, 117.0)),
        Vec2::new(1028.0, 194.0),
        3.2,
    );
    view.sticker(selected, Vec2::new(1028.0, 194.0), 115.0);
    view.label(selected.short_title(), 848.0, 283.0, 28.0, storybook::INK);
    view.paragraph(selected.goal_text(), 848.0, 311.0, 360.0);
    if ui.category == GameCategory::Board {
        board_options(view, save, ui, selected);
    } else {
        stage_options(view, save, selected, ui);
    }
    view.button(
        if ui.category == GameCategory::Board && save.board_mode == BoardMode::Learn {
            "开始学棋"
        } else {
            "开始游戏"
        },
        Vec2::new(848.0, 542.0),
        Vec2::new(360.0, 52.0),
        MenuTarget::Launch,
        true,
    );
    view.label("Enter  →", 1100.0, 568.0, 15.0, storybook::CREAM);
    let hint = match ui.library_focus {
        LibraryFocus::Stage if ui.category == GameCategory::Board => {
            "左右选择 · 上下切换选项 · 确认开始"
        }
        LibraryFocus::Stage => "左右选关 · 上下切换选项 · 确认开始",
        LibraryFocus::Tabs => "左右切换分类 · 下键进入游戏列表",
        LibraryFocus::Games => "点击卡片选游戏，准备好就出发。",
    };
    view.label(hint, 848.0, 609.0, 12.0, storybook::MUTED);
    view.label(
        &format!(
            "方向键 / {}{}{}{}  选择",
            key(save, InputAction::Up),
            key(save, InputAction::Left),
            key(save, InputAction::Down),
            key(save, InputAction::Right)
        ),
        48.0,
        683.0,
        16.0,
        storybook::CREAM,
    );
    view.label(
        &format!(
            "{}  {}     {}  开始     {}  设置",
            key(save, InputAction::Primary),
            if ui.category == GameCategory::Board {
                "模式"
            } else {
                "选关"
            },
            start_key(save),
            key(save, InputAction::Secondary)
        ),
        374.0,
        683.0,
        16.0,
        storybook::CREAM,
    );
    view.label("游戏中按 Esc 回大厅", 1030.0, 683.0, 18.0, storybook::HONEY);
}

fn stage_options(view: &mut View, save: &SaveData, selected: GameKind, ui: &MenuUiState) {
    let index = selected.index();
    let unlocked = save.unlocked_levels[index].min(selected.max_level());
    let level = save.selected_levels[index].clamp(1, unlocked);
    if selected.has_challenges() {
        let earned: u32 = save.stars[index].iter().map(|m| m.count_ones()).sum();
        view.picture(
            view.art.story.collection.token(4, 24.),
            Vec2::new(1090., 377.),
            4.2,
        );
        view.label(
            &format!("{earned} / {}", selected.max_level() * 3),
            1109.,
            377.,
            17.,
            storybook::PINE,
        );
        let current = save.stars[index][level as usize - 1];
        for i in 0..3 {
            let star = view.art.story.challenge_star(current, i, 22.);
            view.picture(star, Vec2::new(860. + i as f32 * 22., 460.), 4.2);
        }
    }
    view.label("最高得分", 848.0, 377.0, 14.0, storybook::MUTED);
    view.label(
        &format!("{:06}", save.high_scores[index]),
        932.0,
        376.0,
        23.0,
        storybook::PINE,
    );
    view.block(
        Vec2::new(1028.0, 401.0),
        Vec2::new(360.0, 1.0),
        storybook::EDGE,
        3.0,
    );
    let stage_on = ui.library_focus == LibraryFocus::Stage && ui.stage_row == 0;
    view.label(
        "选择关卡",
        848.0,
        438.0,
        16.0,
        if stage_on {
            storybook::PINE
        } else {
            storybook::MUTED
        },
    );
    for (x, delta, enabled, label) in [
        (980.0, -1, level > 1, "−"),
        (1164.0, 1, level < unlocked, "+"),
    ] {
        view.surface(
            Vec2::new(x, 416.0),
            Vec2::new(44.0, 44.0),
            Color::srgb(0.94, 0.88, 0.73),
            if enabled {
                storybook::EDGE
            } else {
                Color::srgb(0.85, 0.80, 0.67)
            },
            enabled.then_some(MenuTarget::Stage(delta)),
        );
        view.label(
            label,
            x + 14.0,
            438.0,
            22.0,
            if enabled {
                storybook::INK
            } else {
                storybook::MUTED.with_alpha(0.4)
            },
        );
    }
    view.label(
        &format!("第 {level:02} 关"),
        1050.0,
        438.0,
        20.0,
        if stage_on {
            storybook::PINE
        } else {
            storybook::INK
        },
    );
    if ui.category == GameCategory::Puzzle {
        view.label("年龄档", 848.0, 494.0, 16.0, storybook::MUTED);
        view.surface(
            Vec2::new(980.0, 474.0),
            Vec2::new(228.0, 40.0),
            Color::srgb(0.94, 0.88, 0.73),
            if ui.library_focus == LibraryFocus::Stage && ui.stage_row == 1 {
                storybook::PINE
            } else {
                storybook::EDGE
            },
            Some(MenuTarget::Age),
        );
        view.label(
            &format!("{}     切换", save.age_tier.label()),
            1000.0,
            494.0,
            17.0,
            storybook::INK,
        );
    } else {
        let tip = match selected {
            GameKind::Tank => "按住左键，坦克朝鼠标移动并开火",
            GameKind::BombMaze => "点地面走，点自己放弹，躲开预警圈",
            GameKind::Escort => "左键移动开火，蜂刺靠近时右键开盾",
            GameKind::SuperMario => "左键投掷，按住走，右键长按跳更高",
            GameKind::Contra => "按住左键移动并开火，右键跳跃",
            GameKind::BubbleBobble => "左键发射，点右侧下一颗或右键换球",
            GameKind::MemoryMatch => "点两张牌，找出一样的图案",
            GameKind::Sokoban => "点身边的格子走一步，点箱子推一下",
            GameKind::Mine => "左键跳，右键开钻，悬石先跳再钻",
            GameKind::Rally => "左键转向，右键漂移，空中点跳跃翻滚",
            GameKind::Ruins => "按住左键移动挥剑，右键冲破紫盾",
            GameKind::Spirits => "点招式集星印，点伙伴换属性",
            GameKind::Paint => "左键移动喷墨抢圈，满能量右键泼墨",
            GameKind::Brawl => "左键移动出拳，右键跳，蓝圈时反击",
            GameKind::Dive => "左键移动，右键发声波解锁、催眠水母",
            GameKind::Glide => "左键爬升，松开下降，右键冲过电环",
            GameKind::Ninja => "点相邻格移动，点自己等待，右键隐身",
            GameKind::Knight => "左键移动挥剑，蓝光右键架盾，红光退",
            GameKind::Mage => "左键换路开火，点圆环布阵，右键冰封",
            GameKind::Dragon => "左键移动喂龙，右键喷火，分批送蛋",
            GameKind::Journey => "左键走位挥棒，右键跳跃，点仙市买宝",
            _ => "通关后自动解锁下一关",
        };
        view.label(tip, 848.0, 494.0, 17.0, storybook::PINE);
    }
}

fn board_options(view: &mut View, save: &SaveData, ui: &MenuUiState, selected: GameKind) {
    let focus = |row| {
        if ui.library_focus == LibraryFocus::Stage && ui.stage_row == row {
            storybook::PINE
        } else {
            storybook::MUTED
        }
    };
    view.label("玩法", 848.0, 369.0, 16.0, focus(0));
    for (i, mode) in BoardMode::ALL.into_iter().enumerate() {
        view.button(
            mode.label(),
            Vec2::new(848.0 + i as f32 * 122.0, 387.0),
            Vec2::new(116.0, 42.0),
            MenuTarget::BoardMode(mode),
            mode == save.board_mode,
        );
    }
    if selected == GameKind::Go && save.board_mode != BoardMode::Learn {
        view.label("棋盘", 848.0, 454.0, 16.0, focus(1));
        for (i, size) in [GoSize::Nineteen, GoSize::Nine].into_iter().enumerate() {
            view.button(
                match size {
                    GoSize::Nineteen => "十九路标准盘",
                    GoSize::Nine => "九路练习盘",
                },
                Vec2::new(924.0 + i as f32 * 145.0, 436.0),
                Vec2::new(139.0, 36.0),
                MenuTarget::GoSize(size),
                ui.go_size == size,
            );
        }
        if save.board_mode == BoardMode::Computer {
            view.label("难度", 848.0, 507.0, 16.0, focus(2));
            for (i, level) in Difficulty::ALL.into_iter().enumerate() {
                view.button(
                    level.label(),
                    Vec2::new(924.0 + i as f32 * 72.0, 489.0),
                    Vec2::new(68.0, 36.0),
                    MenuTarget::Difficulty(level),
                    save.difficulty == level,
                );
            }
        }
        return;
    }
    match save.board_mode {
        BoardMode::Computer => {
            view.label("电脑难度", 848.0, 458.0, 16.0, focus(1));
            for (i, level) in Difficulty::ALL.into_iter().enumerate() {
                view.button(
                    level.label(),
                    Vec2::new(848.0 + i as f32 * 92.0, 478.0),
                    Vec2::new(84.0, 40.0),
                    MenuTarget::Difficulty(level),
                    level == save.difficulty,
                );
            }
        }
        BoardMode::Learn => {
            let help = if selected == GameKind::Go {
                "跟着光圈在九路盘学棋。想下十九路，可选人机对弈或同屏双人。"
            } else {
                "跟着光圈动手试，再自己解一道小挑战。"
            };
            view.paragraph(help, 848.0, 459.0, 350.0);
        }
        BoardMode::Local => view.paragraph("两人共用棋盘，轮流执子。", 848.0, 459.0, 350.0),
    }
}

fn build_album(view: &mut View, save: &SaveData) {
    use crate::game::surprise::STAMPS;
    view.rounded(
        Vec2::new(42., 111.),
        Vec2::new(1196., 517.),
        storybook::CREAM,
        0.5,
    );
    let count = save.album.collected();
    view.label(
        &format!("奇遇册   {count} / 16"),
        77.,
        153.,
        29.,
        storybook::INK,
    );
    view.label(
        &format!(
            "每种图案为西游记世界增加 3 枚开局铜钱    ·    已加 {} 枚",
            count * 3
        ),
        610.,
        154.,
        18.,
        storybook::PINE,
    );
    for (i, &(icon, name)) in STAMPS.iter().enumerate() {
        let n = save.album.counts[i];
        let at = Vec2::new(75. + (i % 4) as f32 * 286., 198. + (i / 4) as f32 * 103.);
        view.rounded(
            at,
            Vec2::new(270., 92.),
            if n > 0 {
                Color::srgb(0.82, 0.92, 0.8)
            } else {
                Color::srgb(0.91, 0.87, 0.77)
            },
            1.,
        );
        let mut sprite = view.art.story.collection.token(icon, 70.);
        if n == 0 {
            sprite.color = storybook::INK.with_alpha(0.23);
        }
        view.picture(sprite, at + Vec2::new(48., 46.), 2.);
        view.label(
            if n > 0 { name } else { "尚未遇见" },
            at.x + 98.,
            at.y + 33.,
            21.,
            storybook::INK,
        );
        let detail = if n > 0 {
            format!("遇见 {n} 次")
        } else {
            "通关有机会获得".into()
        };
        view.label(&detail, at.x + 98., at.y + 64., 15., storybook::MUTED);
    }
    view.label(
        "任意游戏获胜或完成棋课都有机会触发奇遇。首次必得，之后最多三次成功就能再遇见。",
        88.,
        681.,
        19.,
        storybook::CREAM,
    );
}

fn build_settings(view: &mut View, save: &SaveData, ui: &MenuUiState) {
    view.label("调到你的节奏", 48.0, 142.0, 34.0, INK);
    view.label("画面、声音和操作，都由你决定。", 48.0, 187.0, 18.0, MUTED);
    view.surface(
        Vec2::new(48.0, 240.0),
        Vec2::new(336.0, 284.0),
        PANEL,
        LINE,
        None,
    );
    view.label("小提示", 72.0, 275.0, 20.0, MINT);
    let tips = [
        "画面比例用于游戏内画布。\n大厅始终保持清晰、完整的布局。",
        "辅助模式放宽跳跃时机，\n适合刚开始玩平台跳跃的朋友。",
        "开启扫描线，找回老电视的感觉。\n关闭后，游戏画面更干净。",
        "震屏会为爆炸和命中增加反馈。\n偏爱平稳画面时可以关闭。",
        "音乐与音效可以分别调节。\n点击 − / +，每次调整 10%。",
        "音乐与音效可以分别调节。\n点击 − / +，每次调整 10%。",
        "分别设置 P1 和 P2 的键盘、手柄。\n同一玩家的冲突键位会自动交换。",
        "回到大厅，选一款游戏继续玩。",
    ];
    view.paragraph(tips[ui.settings_cursor], 72.0, 311.0, 288.0);
    view.label("设置修改后自动保存", 72.0, 487.0, 15.0, GOLD);
    let settings = &save.settings;
    let rows = [
        ("画面比例", settings.display_mode.label().to_string()),
        ("玩法模式", settings.gameplay_profile.label().to_string()),
        (
            "CRT 扫描线",
            if settings.crt_enabled {
                "开启"
            } else {
                "关闭"
            }
            .to_string(),
        ),
        (
            "轻微震屏",
            if settings.screen_shake {
                "开启"
            } else {
                "关闭"
            }
            .to_string(),
        ),
        (
            "音乐音量",
            format!("{}%", (settings.music_volume * 100.0).round() as i32),
        ),
        (
            "音效音量",
            format!("{}%", (settings.sfx_volume * 100.0).round() as i32),
        ),
        ("按键配置", "P1 / P2  →".to_string()),
        ("返回游戏大厅", "→".to_string()),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 116.0 + i as f32 * 64.0;
        let on = i == ui.settings_cursor;
        view.surface(
            Vec2::new(428.0, y),
            Vec2::new(804.0, 54.0),
            if on { RAISED } else { PANEL },
            if on { MINT } else { LINE },
            Some(MenuTarget::Setting(i, 0)),
        );
        view.label(label, 452.0, y + 27.0, 19.0, if on { MINT } else { INK });
        view.label(value, 984.0, y + 27.0, 18.0, INK);
        if i < 6 {
            view.button(
                "−",
                Vec2::new(916.0, y + 6.0),
                Vec2::new(44.0, 42.0),
                MenuTarget::Setting(i, -1),
                false,
            );
            view.button(
                "+",
                Vec2::new(1174.0, y + 6.0),
                Vec2::new(44.0, 42.0),
                MenuTarget::Setting(i, 1),
                false,
            );
        }
        if i == 4 || i == 5 {
            let volume = if i == 4 {
                settings.music_volume
            } else {
                settings.sfx_volume
            };
            for segment in 0..10 {
                view.block(
                    Vec2::new(690.0 + segment as f32 * 17.0, y + 27.0),
                    Vec2::new(12.0, 16.0),
                    if (segment as f32) < (volume * 10.0).round() {
                        MINT
                    } else {
                        LINE
                    },
                    4.0,
                );
            }
        }
    }
    view.label(
        &format!(
            "↑ ↓  选择     ← →  调整     {} / Esc  返回",
            key(save, InputAction::Secondary)
        ),
        48.0,
        683.0,
        16.0,
        storybook::CREAM,
    );
}

fn build_controls(view: &mut View, save: &SaveData, ui: &MenuUiState) {
    view.label("让操作更顺手", 48.0, 142.0, 34.0, INK);
    view.paragraph(
        "点击右侧的键位开始修改，\n再按下新的键盘按键或手柄按钮。",
        48.0,
        180.0,
        330.0,
    );
    let player = if ui.control_player == PlayerSlot::One {
        "P1"
    } else {
        "P2"
    };
    view.button(
        &format!("当前玩家 {player}    切换"),
        Vec2::new(48.0, 274.0),
        Vec2::new(330.0, 52.0),
        MenuTarget::Player,
        false,
    );
    view.paragraph(
        "已有键位发生冲突时会自动交换。\n修改后立即生效，并自动保存。",
        48.0,
        356.0,
        330.0,
    );
    if let Some((_, action, device)) = ui.capture {
        view.surface(
            Vec2::new(48.0, 455.0),
            Vec2::new(330.0, 150.0),
            RAISED,
            MINT,
            None,
        );
        let device = if device == CaptureDevice::Keyboard {
            "键盘"
        } else {
            "手柄"
        };
        view.label(&format!("等待{device}输入…"), 68.0, 490.0, 22.0, MINT);
        view.label(
            &format!("正在修改：{}", action.label()),
            68.0,
            531.0,
            17.0,
            INK,
        );
        view.label("Esc 或右上角按钮取消", 68.0, 574.0, 15.0, MUTED);
    }
    view.label("操作", 452.0, 132.0, 15.0, MUTED);
    view.label("键盘", 762.0, 132.0, 15.0, MUTED);
    view.label("手柄", 1022.0, 132.0, 15.0, MUTED);
    let bindings = save.settings.bindings[ui.control_player.index()];
    for (i, action) in InputAction::ALL.into_iter().enumerate() {
        let y = 155.0 + i as f32 * 52.0;
        let on = i == ui.control_cursor;
        view.surface(
            Vec2::new(428.0, y),
            Vec2::new(804.0, 46.0),
            PANEL,
            LINE,
            None,
        );
        view.label(
            action.label(),
            452.0,
            y + 23.0,
            18.0,
            if on { MINT } else { INK },
        );
        let binding = bindings.binding(action);
        for (x, device, label) in [
            (708.0, CaptureDevice::Keyboard, binding.keyboard.label()),
            (968.0, CaptureDevice::Gamepad, binding.gamepad.label()),
        ] {
            let active = on && ui.control_device == device;
            view.surface(
                Vec2::new(x, y + 4.0),
                Vec2::new(246.0, 38.0),
                RAISED,
                if active { MINT } else { LINE },
                Some(MenuTarget::Binding(i, device)),
            );
            view.label(
                if active && ui.capture.is_some() {
                    "请按键…"
                } else {
                    label
                },
                x + 18.0,
                y + 23.0,
                17.0,
                if active { MINT } else { INK },
            );
        }
    }
    view.label(
        &format!(
            "↑ ↓  选择操作     ← →  选择设备     {}  修改     {}  切换玩家     Esc  返回",
            key(save, InputAction::Primary),
            key(save, InputAction::Reset)
        ),
        48.0,
        683.0,
        16.0,
        storybook::CREAM,
    );
}

pub(super) fn build_menu(
    commands: &mut Commands,
    art: &MenuArt,
    save: &SaveData,
    selected: GameKind,
    ui: &MenuUiState,
) {
    let mut view = View {
        commands,
        art,
        surface_depth: 1.0,
        library: matches!(ui.page, MenuPage::Library | MenuPage::Album),
    };
    if view.library {
        view.picture(
            StoryArt::picture(
                if ui.category == GameCategory::Puzzle {
                    &art.story.collection.desk
                } else {
                    &art.story.meadow
                },
                Vec2::new(1280.0, 720.0),
            ),
            Vec2::new(640.0, 360.0),
            -2.0,
        );
        view.rounded(
            Vec2::new(25.0, 654.0),
            Vec2::new(1230.0, 54.0),
            storybook::INK.with_alpha(0.96),
            0.4,
        );
        view.block(
            Vec2::new(640.0, 44.0),
            Vec2::new(1280.0, 88.0),
            storybook::INK,
            0.0,
        );
        view.picture(
            StoryArt::picture(&art.story.guide, Vec2::splat(70.0)),
            Vec2::new(74.0, 43.0),
            3.0,
        );
        view.label("BaoGames", 124.0, 43.0, 32.0, storybook::CREAM);
        view.label("小熊猫游乐场", 320.0, 45.0, 22.0, storybook::HONEY);
        if ui.page == MenuPage::Library {
            view.button(
                &format!(
                    "{}  奇遇册  {}/16",
                    key(save, InputAction::Reset),
                    save.album.collected()
                ),
                Vec2::new(665., 24.),
                Vec2::new(210., 40.),
                MenuTarget::Album,
                false,
            );
        }
        view.label(
            &format!("共 {} 款游戏", GameKind::ALL.len()),
            924.0,
            45.0,
            18.0,
            storybook::CREAM,
        );
    } else {
        view.block(Vec2::new(640.0, 44.0), Vec2::new(1280.0, 88.0), PANEL, 0.0);
        for (x, y, color) in [
            (0.0, 0.0, MINT),
            (14.0, 0.0, GOLD),
            (0.0, 14.0, INK),
            (14.0, 14.0, MINT),
        ] {
            view.block(Vec2::new(54.0 + x, 37.0 + y), Vec2::splat(10.0), color, 3.0);
        }
        view.label("BaoGames", 94.0, 43.0, 28.0, INK);
        view.label("你的迷你游乐场", 278.0, 46.0, 15.0, MUTED);
        view.block(Vec2::new(640.0, 650.0), Vec2::new(1184.0, 1.0), LINE, 0.0);
    }
    let label = match (ui.page, ui.capture.is_some()) {
        (MenuPage::Library, _) => "系统设置  ↗",
        (_, true) => "取消修改  ×",
        _ => "返回  ←",
    };
    view.button(
        label,
        Vec2::new(1072.0, 24.0),
        Vec2::new(160.0, 40.0),
        if ui.page == MenuPage::Library {
            MenuTarget::Settings
        } else {
            MenuTarget::Back
        },
        false,
    );
    match ui.page {
        MenuPage::Library => build_library(&mut view, save, selected, ui),
        MenuPage::Album => build_album(&mut view, save),
        MenuPage::Settings => build_settings(&mut view, save, ui),
        MenuPage::Controls => build_controls(&mut view, save, ui),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fit_between_tabs_footer_and_detail_panel() {
        for slot in 0..8 {
            let origin = card_origin(slot);
            assert!(origin.x >= 48.0 && origin.x + CARD_SIZE.x < 824.0);
            assert!(origin.y >= 252.0 && origin.y + CARD_SIZE.y < 650.0);
            for other in slot + 1..8 {
                let delta = (origin - card_origin(other)).abs();
                assert!(delta.x > CARD_SIZE.x || delta.y > CARD_SIZE.y);
            }
        }
    }
}
