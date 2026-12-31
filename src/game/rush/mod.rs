//! 飞翼拉力赛的输入缓冲与关卡结算。
mod rally;
mod road;
mod track;
mod view;

use super::model::{GameSession, Goals, SaveData, TapBuffer};
use super::pointer::GamePointer;
use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};
use bevy::prelude::*;
use rally::Rally;
pub(super) use view::{hud, render, setup_stage};

fn approach(value: f32, target: f32, delta: f32) -> f32 {
    value + (target - value).clamp(-delta, delta)
}

fn tick_effect<T>(effect: &mut Option<(T, f32)>, dt: f32) {
    if let Some((_, time)) = effect {
        *time -= dt;
        if *time <= 0. {
            *effect = None;
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Controls {
    steer: f32,
    primary: bool,
    secondary: bool,
    drift: bool,
    brake: bool,
}

#[derive(Resource)]
pub(super) struct RushStage {
    race: Rally,
    controls: Controls,
    jump: TapBuffer,
    ready: bool,
    lucky: bool,
    tailwind: f32,
}

impl RushStage {
    pub(super) fn goals(&self, won: bool) -> Goals {
        Goals::new(
            won,
            ("穿过双环", self.race.rings >= 2),
            ("翻滚落地", self.race.tricks > 0),
        )
    }

    fn new(level: u8) -> Self {
        Self {
            race: Rally::new(level),
            controls: default(),
            jump: default(),
            ready: true,
            lucky: rand::random::<f32>() < 0.35,
            tailwind: 0.,
        }
    }
}

pub(super) fn sample(
    mut stage: ResMut<RushStage>,
    mut session: ResMut<GameSession>,
    actions: Res<ActionState>,
    pointer: Res<GamePointer>,
) {
    use InputAction::*;
    let just =
        |action| actions.just_pressed(PlayerSlot::One, action) || pointer.action == Some(action);
    if session.paused || session.finished || just(Start) || just(Back) {
        stage.controls = default();
        stage.jump = default();
        return;
    }
    if just(Reset) {
        *stage = RushStage::new(session.level);
        session.score = 0;
        session.lives = 3;
        return;
    }
    if stage.ready {
        if [Left, Right, Up, Down, Primary, Secondary]
            .into_iter()
            .any(just)
            || pointer.click.is_some()
            || pointer.right
        {
            stage.ready = false;
        }
        return;
    }
    let RushStage { race, controls, .. } = &mut *stage;
    controls.steer = actions.movement(PlayerSlot::One).x;
    if let Some(p) = pointer.held.or(pointer.pos.filter(|_| pointer.right_held)) {
        controls.steer = ((p.x / road::HALF_WIDTH - race.x) * 5.).clamp(-1., 1.);
    }
    controls.drift = actions.pressed(PlayerSlot::One, Primary) || pointer.right_held;
    controls.brake = actions.pressed(PlayerSlot::One, Down);
    controls.primary |= just(Up);
    controls.secondary |= just(Secondary);
}

pub(super) fn step(
    time: Res<Time<Fixed>>,
    mut stage: ResMut<RushStage>,
    mut session: ResMut<GameSession>,
    mut save: ResMut<SaveData>,
    mut audio: MessageWriter<PlaySfx>,
) {
    if stage.ready || session.paused || session.finished {
        return;
    }
    let sound = tick(time.delta_secs(), &mut stage, &mut session, &mut save);
    if session.finished {
        save.store();
    } else if let Some(sound) = sound {
        audio.write(PlaySfx(sound));
    }
}

fn tick(
    dt: f32,
    stage: &mut RushStage,
    session: &mut GameSession,
    save: &mut SaveData,
) -> Option<SfxKind> {
    let mut input = stage.controls;
    input.primary = stage.jump.take(
        input.primary && stage.race.roll.is_none(),
        stage.race.hop <= dt,
    );
    // 单次动作只交给第一帧物理步，持续转向、刹车和漂移在后续步仍然生效。
    stage.controls = Controls {
        steer: input.steer,
        drift: input.drift,
        brake: input.brake,
        ..default()
    };
    let k = &mut stage.race;
    let sound = k.step(dt, input);
    stage.tailwind = (stage.tailwind - dt).max(0.);
    if stage.lucky && k.tricks > 0 {
        stage.lucky = false;
        stage.tailwind = 1.8;
        k.boost = k.boost.max(4.5);
    }
    if k.distance >= k.finish() {
        session.finished = true;
        session.won = k.rank() <= k.target();
        session.score = k.score();
        session.status = if session.won {
            format!(
                "第 {} 名 · 穿环 {} · 翻滚 {} · {:.1} 秒",
                k.rank(),
                k.rings,
                k.tricks,
                k.time
            )
        } else {
            let tip = if k.failed_roll {
                "跳台起飞后尽早翻滚"
            } else if k.rings == 0 {
                "对准橙色跳台穿环加速"
            } else {
                "尾流蓄满再变道超车"
            };
            format!("第 {} 名，目标{} · {tip}", k.rank(), k.target_label())
        };
        save.record_challenge(session, stage.goals(session.won));
    }
    sound
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishing_updates_only_the_active_game_and_unlocks_only_on_wins() {
        let kind = crate::game::model::GameKind::Rally;
        for (level, won) in [(1, false), (1, true), (10, true), (19, true), (20, true)] {
            let mut save = SaveData::default();
            let index = kind.index();
            save.unlocked_levels[index] = level;
            let mut game = GameSession {
                kind,
                level,
                score: 0,
                lives: 3,
                paused: false,
                finished: false,
                won: false,
                status: String::new(),
            };
            let mut stage = RushStage::new(level);
            stage.ready = false;
            let k = &mut stage.race;
            k.speed = 27.;
            k.rings = 2;
            k.tricks = 1;
            k.distance = k.finish() - 0.1;
            if !won {
                k.rivals = [k.finish() + 1.; 3];
            }
            tick(1. / 60., &mut stage, &mut game, &mut save);
            assert!(game.finished && game.score > 0);
            assert_eq!(game.won, won);
            assert_eq!(
                save.stars[index][level as usize - 1],
                if won { 7 } else { 0 }
            );
            assert_eq!(save.high_scores[index], game.score);
            assert_eq!(save.high_scores.iter().sum::<u32>(), game.score);
            assert_eq!(save.unlocked_levels[index], (level + u8::from(won)).min(20));
        }
    }
}
