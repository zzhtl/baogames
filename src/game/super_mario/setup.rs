use bevy::prelude::*;

use crate::common::constants::{ARENA_H, ARENA_W};
use crate::common::render::UiFont;
use crate::common::settings::{InputAction, PlayerBindings};
use crate::game::hud::hud_text;
use crate::game::model::GameEntity;
use crate::game::storybook::{self, StoryArt};

use super::components::*;
use super::constants::*;
use super::geometry::tile_center;
use super::levels::{build_level_1_1, build_level_1_2, build_level_1_3, build_level_1_4};
use super::palette::{COLOR_COIN, COLOR_QUESTION_DARK};
use super::resources::{MarioControls, MarioStage};
use super::setup_actors::{
    spawn_axe, spawn_bowser, spawn_goomba, spawn_koopa, spawn_player,
};
use super::setup_terrain::{
    spawn_brick, spawn_castle, spawn_dark_block, spawn_flag, spawn_ground, spawn_lava,
    spawn_moving_platform, spawn_pipe_tile, spawn_question, spawn_stone,
};

pub fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    hud_root: Entity,
    level: u8,
    bindings: &PlayerBindings,
) {
    commands.insert_resource(MarioControls::default());
    commands.spawn((
        art.collection
            .horizon(level, Vec2::new(ARENA_W * 1.18, ARENA_H * 1.18)),
        Transform::from_xyz(0.0, 0.0, Z_BG_FAR),
        MarioBackground,
        GameEntity,
    ));

    let message = match level {
        2 => "吃花后按住投掷，连发火球",
        3 => "走到边缘，按住跳跃跳得更远",
        4 => "扔龟壳打首领，再去拿斧头",
        _ => "橡果打乌龟，走近捡壳再扔",
    };
    let sign = art.plaque(
        commands,
        Vec2::new(TILE * 7.0, 62.0),
        Vec2::new(274.0, 42.0),
        storybook::CREAM,
        storybook::EDGE,
        Z_BG_FAR + 1.0,
    );
    hud_text(
        commands,
        font,
        sign,
        message,
        Vec2::ZERO,
        19.0,
        storybook::INK,
        (),
    );

    let mut player_spawn = Vec2::new(2.0 * TILE, FLOOR_Y + TILE);
    let mut goomba_spawns: Vec<Vec2> = Vec::new();
    let mut koopa_green_spawns: Vec<Vec2> = Vec::new();
    let mut koopa_red_spawns: Vec<Vec2> = Vec::new();
    let mut bowser_spawn: Option<Vec2> = None;
    let mut flag_col = 0i32;
    let mut axe_pos: Option<Vec2> = None;
    let map = match level {
        2 => build_level_1_2(),
        3 => build_level_1_3(),
        4 => build_level_1_4(),
        _ => build_level_1_1(),
    };
    let h = map.len() as i32;
    for (row_idx, row) in map.iter().enumerate() {
        for (col_idx, &ch) in row.iter().enumerate() {
            let col = col_idx as i32;
            let row_from_bottom = h - 1 - row_idx as i32;
            let pos = tile_center(col, row_from_bottom);
            match ch {
                'G' => spawn_ground(
                    commands,
                    art,
                    pos,
                    level,
                    row_idx == 0 || map[row_idx - 1].get(col_idx) != Some(&'G'),
                ),
                'B' => spawn_brick(commands, art, pos),
                'Q' => spawn_question(commands, art, font, pos, QuestionContent::Coin),
                'U' => spawn_question(commands, art, font, pos, QuestionContent::Mushroom),
                '*' => spawn_question(commands, art, font, pos, QuestionContent::Star),
                '1' => spawn_question(commands, art, font, pos, QuestionContent::OneUp),
                'S' => spawn_stone(commands, art, pos),
                'D' => spawn_dark_block(commands, pos),
                'p' => spawn_pipe_tile(commands, pos),
                'l' => spawn_lava(commands, pos),
                'L' => spawn_moving_platform(commands, pos, true),
                'H' => spawn_moving_platform(commands, pos, false),
                'o' => spawn_coin(commands, art, pos),
                'f' => {
                    commands.spawn((
                        art.collection.token(1, POWERUP_SIZE + 5.0),
                        Transform::from_translation(pos.extend(Z_POWERUP)),
                        PowerUp {
                            kind: PowerUpKind::FireFlower,
                            vel: Vec2::ZERO,
                            emerge_y_target: pos.y,
                            emerged: true,
                            on_ground: false,
                        },
                        GameEntity,
                    ));
                }
                'F' => {
                    flag_col = col;
                }
                'A' => {
                    axe_pos = Some(pos);
                }
                'M' => {
                    player_spawn = Vec2::new(pos.x, pos.y + (PLAYER_H - TILE) * 0.5);
                }
                'g' => {
                    goomba_spawns.push(Vec2::new(pos.x, pos.y - (TILE - GOOMBA_H) * 0.5));
                }
                'k' => {
                    koopa_green_spawns
                        .push(Vec2::new(pos.x, pos.y - (TILE - KOOPA_H) * 0.5 + 6.0));
                }
                'r' => {
                    koopa_red_spawns
                        .push(Vec2::new(pos.x, pos.y - (TILE - KOOPA_H) * 0.5 + 6.0));
                }
                'b' => {
                    bowser_spawn = Some(pos + Vec2::Y * (BOWSER_H - TILE) * 0.5);
                }
                'C' => spawn_castle(commands, pos),
                _ => {}
            }
        }
    }

    if flag_col != 0 {
        spawn_flag(commands, flag_col);
    }
    if let Some(ap) = axe_pos {
        spawn_axe(commands, ap);
    }

    spawn_player(commands, player_spawn);

    for p in goomba_spawns {
        spawn_goomba(commands, p);
    }
    for p in koopa_green_spawns {
        spawn_koopa(commands, p, KoopaKind::Green);
    }
    for p in koopa_red_spawns {
        spawn_koopa(commands, p, KoopaKind::Red);
    }
    if let Some(p) = bowser_spawn {
        spawn_bowser(commands, p);
    }

    spawn_hud(commands, font, art, hud_root, bindings);

    commands.insert_resource(MarioStage {
        time_left: LEVEL_TIME,
        coins: 0,
        level,
        finish_timer: 0.0,
        player_spawn,
        next_checkpoint_x: 40.0 * TILE,
    });
}

fn spawn_coin(commands: &mut Commands, art: &StoryArt, pos: Vec2) {
    let coin = art.plaque(
        commands,
        pos,
        Vec2::new(19.0, 25.0),
        COLOR_COIN,
        COLOR_QUESTION_DARK,
        Z_COIN,
    );
    commands.entity(coin).insert(Coin);
    commands.spawn((
        art.rounded(Vec2::new(4.0, 13.0), storybook::CREAM),
        Transform::from_xyz(-1.0, 1.0, 0.1),
        ChildOf(coin),
        GameEntity,
    ));
}

fn spawn_hud(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    root: Entity,
    bindings: &PlayerBindings,
) {
    let key = bindings.binding(InputAction::Primary).keyboard.label();
    let attack = format!("{key} / 左键");
    for (label, kind, x, width) in [
        ("得分", HudKind::Score, -294.0, 90.0),
        ("金币", HudKind::Coins, -209.0, 68.0),
        ("世界", HudKind::World, -141.0, 56.0),
        ("时间", HudKind::Time, -77.0, 60.0),
        ("生命", HudKind::Lives, -13.0, 56.0),
        (attack.as_str(), HudKind::Attack, 103.0, 164.0),
    ] {
        let panel = art.plaque(
            commands,
            Vec2::new(x, 241.0),
            Vec2::new(width, 44.0),
            storybook::CREAM,
            storybook::EDGE,
            0.0,
        );
        commands.entity(panel).insert(ChildOf(root));
        let text_x = if kind == HudKind::Attack {
            commands.spawn((
                art.collection.token(5, 32.0),
                Transform::from_xyz(x - 57.0, 241.0, 1.0),
                AttackIcon,
                ChildOf(root),
                GameEntity,
            ));
            x + 17.0
        } else {
            x
        };
        hud_text(
            commands,
            font,
            root,
            label,
            Vec2::new(text_x, 252.0),
            12.5,
            storybook::MUTED,
            (),
        );
        hud_text(
            commands,
            font,
            root,
            "",
            Vec2::new(text_x, 233.0),
            18.0,
            storybook::INK,
            MarioHud { kind },
        );
    }
}
