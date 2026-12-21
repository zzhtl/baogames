use bevy::prelude::*;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::render::set_text;
use crate::game::model::{GameKind, GameSession, SaveData};
use crate::game::puzzle::PuzzleControls;

use super::components::*;
use super::constants::*;
use super::resources::MazeStage;
use crate::game::storybook::{StoryArt, TileArt};

pub fn maze_input(
    mut controls: ResMut<PuzzleControls>,
    time: Res<Time>,
    session: Res<GameSession>,
    mut stage: ResMut<MazeStage>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.kind != GameKind::MazeRun || session.paused || session.finished {
        return;
    }
    let dt = time.delta_secs();
    stage.time_left = (stage.time_left - dt).max(0.0);
    stage.message_clock = (stage.message_clock - dt).max(0.0);
    stage.move_cd = (stage.move_cd - dt).max(0.0);

    if controls.take_reset() {
        stage.player = stage.start;
        stage.destination = None;
        stage.message = "回到起点".to_string();
        stage.message_clock = 1.0;
        sfx.write(PlaySfx(SfxKind::Flip));
        return;
    }
    controls.take_primary();
    controls.take_secondary();

    let buffered = controls.take_dir();
    let clicked = controls.take_cell(stage.layout);
    let keyboard = buffered.or_else(|| controls.held_dir());
    if keyboard.is_some() {
        stage.destination = None;
    } else if let Some((x, y)) = clicked {
        stage.destination = None;
        if (x, y) == stage.player {
            return;
        }
        if !stage.is_visible(x, y)
            || stage.is_wall(x, y)
            || (x != stage.player.0 && y != stage.player.1)
        {
            stage.message = "点同一直线上的路口".to_string();
            stage.message_clock = 1.1;
            return;
        }
        stage.destination = Some((x, y));
    }
    let immediate = buffered.is_some() || clicked.is_some();
    if !immediate && stage.move_cd > 0.0 {
        return;
    }
    let Some(dir) = keyboard.or_else(|| {
        stage
            .destination
            .map(|(x, y)| ((x - stage.player.0).signum(), (y - stage.player.1).signum()))
    }) else {
        return;
    };

    let (nc, nr) = (stage.player.0 + dir.0, stage.player.1 + dir.1);
    if let Some(index) = stage.locked_gate((nc, nr)) {
        stage.destination = None;
        stage.message = if index == 0 {
            "蓝门锁住了，找蓝色圆钮"
        } else {
            "橙门锁住了，找橙色方钮"
        }
        .to_string();
        stage.message_clock = 1.0;
        if immediate {
            sfx.write(PlaySfx(SfxKind::Deny));
        }
        return;
    }
    if stage.is_wall(nc, nr) {
        stage.destination = None;
        // 撞墙时缩短冷却，长按贴着墙拐弯才跟手。
        stage.move_cd = MOVE_COOLDOWN * 0.5;
        if immediate {
            sfx.write(PlaySfx(SfxKind::Deny));
        }
        return;
    }
    stage.player = (nc, nr);
    stage.steps += 1;
    stage.move_cd = if buffered.is_some() {
        REPEAT_DELAY
    } else {
        MOVE_COOLDOWN
    };
    if stage.destination == Some(stage.player) {
        stage.destination = None;
    }
    if let Some(index) = stage.index(nc, nr) {
        if stage.visited[index] {
            stage.backtracks += 1;
        } else {
            stage.visited[index] = true;
        }
    }

    if let Some(index) = stage.switches.iter().position(|s| s.pad == stage.player) {
        stage.active = Some(index);
        stage.message = if index == 0 {
            "蓝门打开了！"
        } else {
            "橙门打开了！"
        }
        .to_string();
        stage.message_clock = 1.2;
        sfx.write(PlaySfx(SfxKind::Flip));
        return;
    }
    if stage.key == Some((nc, nr)) && !stage.has_key {
        stage.has_key = true;
        stage.message = "拿到钥匙了！".to_string();
        stage.message_clock = 1.6;
        sfx.write(PlaySfx(SfxKind::Coin));
        return;
    }
    if (nc, nr) == stage.exit && !stage.exit_open() {
        stage.message = "先找到钥匙".to_string();
        stage.message_clock = 1.4;
        sfx.write(PlaySfx(SfxKind::Deny));
        return;
    }
    sfx.write(PlaySfx(SfxKind::MenuMove));
}

pub fn maze_render_sync(
    art: Res<StoryArt>,
    time: Res<Time>,
    session: Res<GameSession>,
    stage: Res<MazeStage>,
    mut player_q: Query<&mut Transform, With<MazePlayer>>,
    mut floor_q: Query<(&MazeTile, &mut Sprite), With<MazeFloor>>,
) {
    if session.kind != GameKind::MazeRun {
        return;
    }
    if let Ok(mut transform) = player_q.single_mut() {
        let target = stage.layout.cell_center(stage.player.0, stage.player.1);
        let blend = (time.delta_secs() * PLAYER_BLEND).min(1.0);
        transform.translation.x += (target.x - transform.translation.x) * blend;
        transform.translation.y += (target.y - transform.translation.y) * blend;
    }
    for (tile, mut sprite) in &mut floor_q {
        let walked = stage
            .index(tile.col, tile.row)
            .is_some_and(|index| stage.visited[index]);
        let image = if walked { &art.walked } else { &art.floor };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

pub fn maze_marker_sync(
    time: Res<Time>,
    session: Res<GameSession>,
    stage: Res<MazeStage>,
    mut exit_q: Query<(&mut Sprite, &mut Transform), With<MazeExit>>,
    mut key_q: Query<&mut Transform, (With<MazeKey>, Without<MazeExit>)>,
) {
    if let Ok((mut sprite, mut transform)) = exit_q.single_mut() {
        if !session.paused && !session.finished && stage.exit_open() {
            transform.scale = Vec3::splat(1.0 + 0.026 * (time.elapsed_secs() * 3.0).sin());
        }
        let rect = Some(
            if stage.exit_open() {
                TileArt::OpenGate
            } else {
                TileArt::ClosedGate
            }
            .rect(),
        );
        if sprite.rect != rect {
            sprite.rect = rect;
        }
    }
    if let Ok(mut transform) = key_q.single_mut()
        && !session.paused
        && !session.finished
    {
        transform.rotation = Quat::from_rotation_z(0.07 * (time.elapsed_secs() * 3.1).sin());
    }
}

/// 地块、脚印和标记随雾一起隐藏；已拿走的钥匙始终隐藏。
pub fn maze_fog_sync(
    session: Res<GameSession>,
    stage: Res<MazeStage>,
    mut tiles: Query<(
        &MazeTile,
        &mut Visibility,
        Has<MazeKey>,
        Option<&MazeBarrier>,
    )>,
) {
    if session.kind != GameKind::MazeRun {
        return;
    }
    for (tile, mut visibility, key, gate) in &mut tiles {
        let target = if stage.is_visible(tile.col, tile.row)
            && !(key && stage.has_key)
            && !gate.is_some_and(|g| stage.active == Some(g.0))
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != target {
            *visibility = target;
        }
    }
}

pub fn maze_check_finish(
    mut session: ResMut<GameSession>,
    mut save: ResMut<SaveData>,
    stage: Res<MazeStage>,
) {
    if session.kind != GameKind::MazeRun || session.finished {
        return;
    }
    let idx = session.kind.index();
    if stage.is_cleared() {
        let time_bonus = (stage.time_left * 2.0) as u32;
        // 钥匙和按钮都在尽头，必要的折返不扣分。
        let penalty = if stage.key.is_some() {
            0
        } else {
            stage.backtracks * BACKTRACK_PENALTY
        };
        session.score += (100 + time_bonus).saturating_sub(penalty);
        session.finished = true;
        session.won = true;
        session.status = format!(
            "走了 {} 步 · 回头 {} · 奖励 +{}",
            stage.steps, stage.backtracks, time_bonus,
        );
        if session.score > save.high_scores[idx] {
            save.high_scores[idx] = session.score;
        }
        let next = (session.level + 1).min(GameKind::MazeRun.max_level());
        if next > save.unlocked_levels[idx] {
            save.unlocked_levels[idx] = next;
        }
        save.store();
        return;
    }
    if stage.time_left <= 0.0 {
        session.finished = true;
        session.won = false;
        session.status = if stage.exit_open() {
            "时间到，没能走到出口".to_string()
        } else {
            "时间到，钥匙还没找到".to_string()
        };
        if session.score > save.high_scores[idx] {
            save.high_scores[idx] = session.score;
            save.store();
        }
    }
}

pub fn maze_hud_update(
    session: Res<GameSession>,
    save: Res<SaveData>,
    stage: Res<MazeStage>,
    mut hud: Query<&mut Text2d, (With<MazeHud>, Without<MazeScoreHud>, Without<MazeMessage>)>,
    mut score_hud: Query<&mut Text2d, (With<MazeScoreHud>, Without<MazeHud>, Without<MazeMessage>)>,
    mut msg: Query<&mut Text2d, (With<MazeMessage>, Without<MazeHud>, Without<MazeScoreHud>)>,
) {
    if session.kind != GameKind::MazeRun {
        return;
    }
    if let Ok(mut t) = hud.single_mut() {
        let key_state = match (stage.key.is_some(), stage.has_key) {
            (false, _) => "",
            (true, true) => " · 已有钥匙",
            (true, false) => " · 寻找钥匙",
        };
        set_text(
            &mut t,
            &format!(
                "第 {} 关 · {:.0} 秒{}",
                session.level,
                stage.time_left.max(0.0),
                key_state,
            ),
        );
    }
    if let Ok(mut t) = score_hud.single_mut() {
        let high = save.high_scores[GameKind::MazeRun.index()].max(session.score);
        set_text(
            &mut t,
            &format!(
                "得分 {}   纪录 {}   步数 {}",
                session.score, high, stage.steps
            ),
        );
    }
    if let Ok(mut t) = msg.single_mut() {
        let value = if session.finished {
            ""
        } else if stage.message_clock > 0.0 {
            stage.message.as_str()
        } else {
            stage.hint()
        };
        set_text(&mut t, value);
    }
}
