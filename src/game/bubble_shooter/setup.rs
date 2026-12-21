use bevy::prelude::*;
use rand::prelude::*;

use crate::common::px::px;
use crate::common::render::{UiFont, rect, text};
use crate::game::hud::hud_text;
use crate::game::model::{GameEntity, GameKind};
use crate::game::storybook::{self, StoryArt};

use super::components::*;
use super::constants::*;
use super::grid::{cell_to_pos, cols_in_row, level_idx};
use super::resources::{BubbleAssets, BubbleControls, BubbleStage};

pub(super) fn opening(li: usize, rng: &mut impl Rng) -> (Vec<Vec<Option<u8>>>, u8, u8) {
    let mut colors: Vec<_> = (0..COLORS_BY_LEVEL[li]).collect();
    colors.shuffle(rng);
    let flip = rng.gen_bool(0.5);
    let mut grid = vec![vec![None; COLS_EVEN as usize]; ROWS_MAX];
    for (r, row) in FORMATIONS[li - 1].1.iter().enumerate() {
        for (c, tile) in row.bytes().enumerate() {
            if tile != b'.' {
                let x = if flip { row.len() - 1 - c } else { c };
                grid[r][x] = Some(colors[(tile - b'0') as usize]);
            }
        }
    }
    (grid, colors[0], colors[1])
}

pub fn setup_stage(
    commands: &mut Commands,
    assets: &BubbleAssets,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
) {
    commands.insert_resource(BubbleControls::default());
    paint_field(commands, art);

    let li = level_idx(level);
    let colors_count = COLORS_BY_LEVEL[li];
    let max_shots = SHOTS_TO_DESCEND_BY_LEVEL[li];
    let (grid, current, next) = opening(li, &mut thread_rng());
    for r in 0..ROWS_MAX {
        for c in 0..cols_in_row(r as i32) {
            if let Some(color_id) = grid[r][c as usize] {
                spawn_grid_bubble(commands, assets, c, r as i32, color_id, 0);
            }
        }
    }

    paint_cannon(commands, art);

    spawn_loaded_bubble(commands, assets, current, 0.0);
    spawn_next_preview(commands, assets, font, art, next);
    spawn_aim_dots(commands, assets, current);
    spawn_hud(commands, font, art, hud_root);

    commands.insert_resource(BubbleStage {
        grid,
        descend: 0,
        aim: 0.0,
        current,
        next,
        shot_active: false,
        shots_left_for_descend: max_shots,
        max_shots_per_descend: max_shots,
        colors_count,
        message: match level {
            1 => "移动鼠标瞄准，点击发射",
            2 => "点右侧泡泡，换一颗再发射",
            3..=5 => "打断上面的连接，下方泡泡会一起掉落",
            _ => "借侧墙反弹，瞄准连接处",
        }
        .to_string(),
        message_clock: 2.4,
        flash_clock: 0.0,
        recoil_clock: 0.0,
        combo_streak: 0,
    });
}

fn paint_field(commands: &mut Commands, art: &StoryArt) {
    let center = Vec2::new(PLAY_OFFSET_X, 0.0);
    let size = Vec2::new(PLAY_W, PLAY_H);
    art.plaque(
        commands,
        center,
        size + Vec2::splat(7.0),
        storybook::PINE,
        storybook::EDGE,
        -1.5,
    );
    let field = Sprite {
        rect: Some(Rect::new(282.0, 0.0, 946.0, 720.0)),
        color: Color::srgb(0.80, 0.92, 0.94),
        ..StoryArt::picture(&art.collection.lagoon, size)
    };
    commands.spawn((
        field,
        Transform::from_translation(center.extend(-0.9)),
        GameEntity,
    ));
    // 顶部"天花板"：更柔的棕红
    rect(
        commands,
        Vec2::new(PLAY_OFFSET_X, PLAY_TOP - 4.0),
        Vec2::new(PLAY_W, 8.0),
        Color::srgb(0.86, 0.52, 0.72),
        GameEntity,
    )
    .insert(BubbleCeiling);
    // 死亡线：警示红虚线
    for i in 0..16 {
        let x = PLAY_LEFT + 6.0 + i as f32 * (PLAY_W - 12.0) / 16.0 + 8.0;
        rect(
            commands,
            Vec2::new(x, DEAD_Y),
            Vec2::new(14.0, 3.0),
            Color::srgb(0.96, 0.42, 0.45),
            GameEntity,
        )
        .insert(BubbleDeadLine);
    }
}

fn paint_cannon(commands: &mut Commands, art: &StoryArt) {
    for (y, size, color) in [
        (-19.0, Vec2::new(79.0, 15.0), storybook::EDGE),
        (-16.0, Vec2::new(76.0, 13.0), storybook::HONEY),
        (-6.0, Vec2::new(47.0, 23.0), storybook::PINE),
    ] {
        commands.spawn((
            art.rounded(size, color),
            Transform::from_xyz(CANNON_X, CANNON_Y + y, 0.5),
            GameEntity,
        ));
    }
    // 炮管 (旋转的)：枪管 + 高光 + 口环
    let barrel = commands
        .spawn((
            Sprite::from_color(Color::srgb(0.23, 0.65, 0.64), Vec2::new(16.0, 46.0)),
            Transform {
                translation: Vec3::new(CANNON_X, CANNON_Y + 22.0, Z_CANNON),
                rotation: Quat::IDENTITY,
                ..default()
            },
            CannonBarrel,
            GameEntity,
        ))
        .id();
    commands
        .spawn((
            Sprite::from_color(Color::srgb(0.88, 0.76, 1.0), Vec2::new(4.0, 42.0)),
            Transform::from_xyz(-4.0, 0.0, 0.02),
            GameEntity,
        ))
        .insert(ChildOf(barrel));
    commands
        .spawn((
            Sprite::from_color(Color::srgb(0.52, 0.34, 0.70), Vec2::new(18.0, 6.0)),
            Transform::from_xyz(0.0, 22.0, 0.02),
            GameEntity,
        ))
        .insert(ChildOf(barrel));
}

pub fn spawn_loaded_bubble(
    commands: &mut Commands,
    assets: &BubbleAssets,
    current: u8,
    aim: f32,
) {
    let loaded_pos = Vec2::new(CANNON_X, CANNON_Y) + super::grid::aim_dir(aim) * 6.0;
    commands
        .spawn((
            Sprite {
                image: assets.stamped[current as usize].clone(),
                color: palette(current),
                custom_size: Some(Vec2::splat(BUBBLE_D - 4.0)),
                ..default()
            },
            Transform::from_translation(loaded_pos.extend(Z_CANNON + 0.1)),
            LoadedBubble,
            BubbleColor(current),
            GameEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Sprite {
                    image: assets.highlight.clone(),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.85),
                    custom_size: Some(Vec2::splat(12.0)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(-6.0, 6.0, 0.05)),
            ));
        });
}

fn spawn_next_preview(
    commands: &mut Commands,
    assets: &BubbleAssets,
    font: &UiFont,
    art: &StoryArt,
    next: u8,
) {
    let preview_x = PREVIEW_X;
    let preview_y = PREVIEW_Y;
    art.plaque(
        commands,
        Vec2::new(preview_x, preview_y),
        Vec2::new(PREVIEW_W, PREVIEW_H),
        storybook::CREAM,
        storybook::EDGE,
        0.0,
    );
    text(
        commands,
        font,
        "下一颗 · 点我交换",
        Vec2::new(preview_x, preview_y + 24.0),
        16.0,
        storybook::MUTED,
        GameEntity,
    );
    let preview_y = preview_y - 11.0;
    commands
        .spawn((
            Sprite {
                image: assets.stamped[next as usize].clone(),
                color: palette(next),
                custom_size: Some(Vec2::splat(BUBBLE_D - 6.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(preview_x, preview_y, Z_CANNON - 0.1)),
            NextBubbleSprite,
            BubbleColor(next),
            GameEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Sprite {
                    image: assets.highlight.clone(),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.8),
                    custom_size: Some(Vec2::splat(10.0)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(-5.0, 5.0, 0.05)),
            ));
        });
}

fn spawn_aim_dots(commands: &mut Commands, assets: &BubbleAssets, current: u8) {
    for i in 0..AIM_DOT_COUNT {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.4, 0.32, 0.52, 0.7), Vec2::splat(5.0)),
            Transform::from_translation(Vec3::new(
                CANNON_X,
                CANNON_Y + 50.0 + i as f32 * 18.0,
                Z_CANNON - 0.2,
            )),
            AimDot { idx: i },
            GameEntity,
        ));
    }
    commands.spawn((
        Sprite {
            image: assets.stamped[current as usize].clone(),
            color: palette(current).with_alpha(0.34),
            custom_size: Some(Vec2::splat(BUBBLE_D - 3.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(CANNON_X, CANNON_Y + 80.0, Z_CANNON - 0.15)),
        AimLanding,
        BubbleColor(current),
        GameEntity,
    ));
}

fn spawn_hud(commands: &mut Commands, font: &UiFont, art: &StoryArt, root: Entity) {
    art.arcade_panel(commands, font, root, GameKind::BubbleBobble);
    for (i, (label, marker)) in [
        ("得分", BubbleHud::Score),
        ("纪录", BubbleHud::Record),
        ("关卡", BubbleHud::Level),
        ("剩余", BubbleHud::Left),
        ("连消", BubbleHud::Streak),
        ("距离下移", BubbleHud::UntilDrop),
    ]
    .into_iter()
    .enumerate()
    {
        art.arcade_row(commands, font, root, i, label, marker);
    }
    hud_text(
        commands,
        font,
        root,
        "",
        Vec2::new(PLAY_OFFSET_X, px(-58.0)),
        17.0,
        Color::WHITE,
        BubbleMessage,
    );
}

/// 生成一颗网格泡泡，返回主体实体；高光作为子实体随父亲一起变换与销毁。
pub fn spawn_grid_bubble(
    commands: &mut Commands,
    assets: &BubbleAssets,
    col: i32,
    row: i32,
    color_id: u8,
    descend: usize,
) -> Entity {
    let pos = cell_to_pos(col, row, descend);
    commands
        .spawn((
            Sprite {
                image: assets.stamped[color_id as usize].clone(),
                color: palette(color_id),
                custom_size: Some(Vec2::splat(BUBBLE_D - 2.0)),
                ..default()
            },
            Transform::from_translation(pos.extend(Z_BUBBLE)),
            GridBubble,
            BubbleCell { col, row },
            BubbleColor(color_id),
            GameEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Sprite {
                    image: assets.highlight.clone(),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.8),
                    custom_size: Some(Vec2::splat(12.0)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(-5.5, 5.5, 0.05)),
            ));
        })
        .id()
}

/// 生成飞行中的泡泡（不进网格），返回主体实体。
pub fn spawn_flying_bubble(
    commands: &mut Commands,
    assets: &BubbleAssets,
    pos: Vec2,
    vel: Vec2,
    color_id: u8,
) {
    commands
        .spawn((
            Sprite {
                image: assets.stamped[color_id as usize].clone(),
                color: palette(color_id),
                custom_size: Some(Vec2::splat(BUBBLE_D - 4.0)),
                ..default()
            },
            Transform::from_translation(pos.extend(Z_FLYING)),
            FlyingBubble { vel, spin: 0.0 },
            BubbleColor(color_id),
            GameEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Sprite {
                    image: assets.highlight.clone(),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.85),
                    custom_size: Some(Vec2::splat(11.0)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(-5.0, 5.0, 0.05)),
            ));
        });
}

#[test]
fn each_opening_has_distinct_choices_connected_to_the_ceiling() {
    use super::grid::{available_colors, floating_cells};
    let mut rng = StdRng::seed_from_u64(429);
    let mut shapes = std::collections::HashSet::new();
    for (level, &count) in COLORS_BY_LEVEL.iter().enumerate().skip(1) {
        let (grid, current, next) = opening(level, &mut rng);
        let colors = available_colors(&grid);
        assert!(floating_cells(&grid).is_empty(), "level {level}");
        assert_eq!(colors.len(), count as usize);
        assert!(colors.contains(&current) && colors.contains(&next) && current != next);
        let silhouette = grid
            .iter()
            .flatten()
            .map(Option::is_some)
            .collect::<Vec<_>>();
        assert!(shapes.insert(silhouette), "repeated layout, level {level}");
    }
}
