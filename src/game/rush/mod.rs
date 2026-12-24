//! 跑酷和赛车共用跟随视角、输入缓冲和结算。
mod kart;
mod road;
mod runner;
mod track;
mod view;

use super::model::{GameKind, GameSession, SaveData};
use super::pointer::GamePointer;
use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};
use bevy::prelude::*;
use kart::Kart;
use runner::Runner;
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
    lane: Option<i8>,
    change: i8,
    steer: f32,
    primary: bool,
    secondary: bool,
    use_item: bool,
    drift: bool,
    brake: bool,
}

enum Course {
    Run(Runner),
    Race(Kart),
}

#[derive(Resource)]
pub(super) struct RushStage {
    course: Course,
    controls: Controls,
    ready: bool,
}

impl RushStage {
    fn new(kind: GameKind, level: u8) -> Self {
        Self {
            course: match kind {
                GameKind::Runner => Course::Run(Runner::new(level)),
                GameKind::Kart => Course::Race(Kart::new(level)),
                _ => unreachable!(),
            },
            controls: default(),
            ready: true,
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
        return;
    }
    if just(Reset) {
        *stage = RushStage::new(session.kind, session.level);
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
    let RushStage {
        course, controls, ..
    } = &mut *stage;
    match course {
        Course::Run(run) => {
            if let Some(pos) = pointer.click {
                controls.lane = Some(road::Road::clicked_lane(run, pos));
            }
            if just(Left) || just(Right) {
                controls.change = just(Right) as i8 - just(Left) as i8;
            }
            controls.primary |= just(Primary) || just(Up) || pointer.right;
            controls.secondary |= just(Secondary) || just(Down);
        }
        Course::Race(k) => {
            controls.steer = actions.movement(PlayerSlot::One).x;
            if let Some(p) = pointer.held.or(pointer.pos.filter(|_| pointer.right_held)) {
                controls.steer = ((p.x / road::HALF_WIDTH - k.x) * 5.).clamp(-1., 1.);
            }
            controls.drift = actions.pressed(PlayerSlot::One, Primary) || pointer.right_held;
            controls.brake = actions.pressed(PlayerSlot::One, Down);
            controls.use_item |= just(Up) && k.held.is_some();
            controls.secondary |=
                just(Secondary) || (just(Up) && k.held.is_none() && pointer.action != Some(Up));
        }
    }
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
    let input = stage.controls;
    // 单次动作只交给第一帧物理步，持续转向、刹车和漂移在后续步仍然生效。
    stage.controls = Controls {
        steer: input.steer,
        drift: input.drift,
        brake: input.brake,
        ..default()
    };
    let sound = match &mut stage.course {
        Course::Run(run) => {
            let sound = run.step(dt, input);
            session.lives = run.lives;
            session.score = run.score();
            if run.distance >= run.finish || run.lives <= 0 {
                session.finished = true;
                session.won = run.lives > 0;
                session.status =
                    format!("跑了 {} 米 · 拾到 {} 颗星", run.distance as u32, run.stars);
            }
            sound
        }
        Course::Race(k) => {
            let sound = k.step(dt, input);
            if k.distance >= k.finish() {
                session.finished = true;
                session.won = k.rank() <= k.target();
                session.score = k.score();
                session.status = format!(
                    "第 {} 名 · 用时 {:.1} 秒 · 目标{}",
                    k.rank(),
                    k.time,
                    k.target_label()
                );
            }
            sound
        }
    };
    if session.finished {
        let index = session.kind.index();
        save.high_scores[index] = save.high_scores[index].max(session.score);
        if session.won {
            let next = (session.level + 1).min(session.kind.max_level());
            save.unlocked_levels[index] = save.unlocked_levels[index].max(next);
        }
    }
    sound
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishing_updates_only_the_active_game_and_unlocks_only_on_wins() {
        for kind in [GameKind::Runner, GameKind::Kart] {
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
                let mut stage = RushStage::new(kind, level);
                stage.ready = false;
                match &mut stage.course {
                    Course::Run(r) if won => {
                        r.rows.clear();
                        r.trail.clear();
                        r.distance = r.finish - 0.1;
                    }
                    Course::Run(r) => {
                        r.lives = 1;
                        r.distance = r.rows.last().unwrap().at - 0.1;
                    }
                    Course::Race(k) => {
                        k.speed = 27.;
                        k.distance = k.finish() - 0.1;
                        if !won {
                            k.rivals = [k.finish() + 1.; 3];
                        }
                    }
                }
                tick(1. / 60., &mut stage, &mut game, &mut save);
                assert!(game.finished && game.score > 0);
                assert_eq!(game.won, won);
                assert_eq!(save.high_scores[index], game.score);
                assert_eq!(save.high_scores.iter().sum::<u32>(), game.score);
                assert_eq!(save.unlocked_levels[index], (level + u8::from(won)).min(20));
            }
        }
    }
}
