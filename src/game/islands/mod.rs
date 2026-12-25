//! 风铃群岛的冒险故事，共用开场、输入和关卡进度。计时单位为 60 Hz 固定帧。
mod brawl;
mod dive;
mod dragon;
mod escort;
mod glide;
mod knight;
mod mage;
mod mine;
mod ninja;
mod paint;
mod ruins;
mod spirits;
mod view;

use super::model::{GameKind, GameSession, SaveData};
use super::pointer::GamePointer;
use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};
use bevy::prelude::*;
use paint::Paint;
use ruins::Ruins;
use spirits::Duel;
pub(super) use view::{render, setup_stage};

#[derive(Default, Clone, Copy)]
struct Controls {
    direction_pressed: IVec2,
    movement: Vec2,
    target: Option<Vec2>,
    held: bool,
    primary: bool,
    secondary: bool,
    click: Option<Vec2>,
}

impl Controls {
    fn direction(self, pos: Vec2) -> Vec2 {
        let dir = self.target.map_or(self.movement, |p| {
            let delta = p - pos;
            if delta.length() < 5. {
                Vec2::ZERO
            } else {
                delta
            }
        });
        dir.normalize_or_zero()
    }
}

// 两个俯视场地用相同的 9×5 格坐标摆放物件。角色在格间自由移动。
fn point(col: usize, row: usize) -> Vec2 {
    Vec2::new(col as f32 - 4., 2. - row as f32) * 66.
}

fn walk(pos: &mut Vec2, delta: Vec2, obstacles: &[Vec2]) {
    let bounds = Vec2::new(284., 154.);
    for axis in 0..2 {
        let mut next = *pos;
        next[axis] += delta[axis];
        if !obstacles
            .iter()
            .any(|&p| (p - next).abs().max_element() < 32.)
        {
            *pos = next.clamp(-bounds, bounds);
        }
    }
}

enum Game {
    Escort(escort::Escort),
    Ninja(ninja::Ninja),
    Knight(knight::Knight),
    Mage(mage::Mage),
    Dragon(dragon::Dragon),

    Ruins(Ruins),
    Spirits(Duel),
    Paint(Box<Paint>),
    Mine(mine::Mine),
    Brawl(brawl::Brawl),
    Dive(dive::Dive),
    Glide(glide::Glide),
}

#[derive(Resource)]
pub(super) struct Stage {
    game: Game,
    ready: bool,
    controls: Controls,
    frame: u32,
}

impl Stage {
    fn new(kind: GameKind, level: u8) -> Self {
        let game = match kind {
            GameKind::Escort => Game::Escort(escort::Escort::new(level)),
            GameKind::Ninja => Game::Ninja(ninja::Ninja::new(level)),
            GameKind::Knight => Game::Knight(knight::Knight::new(level)),
            GameKind::Mage => Game::Mage(mage::Mage::new(level)),
            GameKind::Dragon => Game::Dragon(dragon::Dragon::new(level)),
            GameKind::Ruins => Game::Ruins(Ruins::new(level)),
            GameKind::Spirits => Game::Spirits(Duel::new(level)),
            GameKind::Paint => Game::Paint(Box::new(Paint::new(level))),
            GameKind::Mine => Game::Mine(mine::Mine::new(level)),
            GameKind::Brawl => Game::Brawl(brawl::Brawl::new(level)),
            GameKind::Dive => Game::Dive(dive::Dive::new(level)),
            GameKind::Glide => Game::Glide(glide::Glide::new(level)),
            _ => unreachable!(),
        };
        Self {
            game,
            ready: true,
            controls: default(),
            frame: 0,
        }
    }

    fn tick(&mut self, session: &mut GameSession) -> Option<SfxKind> {
        self.frame += 1;
        let input = self.controls;
        // 同一渲染帧内的后续固定步只沿用持续按压。
        self.controls = Controls {
            movement: input.movement,
            target: input.target,
            held: input.held,
            ..default()
        };
        match &mut self.game {
            Game::Escort(game) => game.step(input, session, self.frame),
            Game::Ninja(game) => game.step(input, session, self.frame),
            Game::Knight(game) => game.step(input, session, self.frame),
            Game::Mage(game) => game.step(input, session, self.frame),
            Game::Dragon(game) => game.step(input, session, self.frame),
            Game::Ruins(game) => game.step(input, session, self.frame),
            Game::Spirits(game) => game.step(input, session),
            Game::Paint(game) => game.step(input, session, self.frame),
            Game::Mine(game) => game.step(input, session),
            Game::Brawl(game) => game.step(input, session, self.frame),
            Game::Dive(game) => game.step(input, session, self.frame),
            Game::Glide(game) => game.step(input, session),
        }
    }
}

pub(super) fn sample(
    mut stage: ResMut<Stage>,
    mut session: ResMut<GameSession>,
    actions: Res<ActionState>,
    pointer: Res<GamePointer>,
) {
    use InputAction::*;
    let just = |a| actions.just_pressed(PlayerSlot::One, a) || pointer.action == Some(a);
    if session.paused || session.finished {
        return;
    }
    if just(Start) || just(Back) {
        stage.controls = default();
        return;
    }
    if just(Reset) {
        *stage = Stage::new(session.kind, session.level);
        session.score = 0;
        session.lives = 3;
        return;
    }
    if stage.ready {
        if pointer.click.is_some() || [Primary, Left, Right, Up, Down].into_iter().any(just) {
            stage.ready = false;
            stage.frame = 0;
        }
        return;
    }
    let c = &mut stage.controls;
    c.movement = actions.movement(PlayerSlot::One);
    let pressed = IVec2::new(
        just(Right) as i32 - just(Left) as i32,
        just(Up) as i32 - just(Down) as i32,
    );
    if pressed != IVec2::ZERO {
        c.direction_pressed = pressed;
    }
    c.target = pointer.held;
    c.held = actions.pressed(PlayerSlot::One, Primary) || pointer.held.is_some();
    c.primary |=
        just(Primary) || pointer.click.is_some() || (session.kind == GameKind::Mine && just(Up));
    c.secondary |=
        just(Secondary) || pointer.right || (session.kind == GameKind::Brawl && just(Up));
    c.click = pointer.click.or(c.click);
}

pub(super) fn step(
    mut stage: ResMut<Stage>,
    mut session: ResMut<GameSession>,
    mut save: ResMut<SaveData>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if session.paused || session.finished {
        return;
    }
    if stage.ready {
        stage.frame += 1;
        return;
    }
    let sound = stage.tick(&mut session);
    if session.finished {
        record(&session, &mut save);
        save.store();
    } else if let Some(sound) = sound {
        sfx.write(PlaySfx(sound));
    }
}

fn record(session: &GameSession, save: &mut SaveData) {
    let i = session.kind.index();
    save.high_scores[i] = save.high_scores[i].max(session.score);
    if session.won {
        let next = (session.level + 1).min(session.kind.max_level());
        save.unlocked_levels[i] = save.unlocked_levels[i].max(next);
    }
}

#[cfg(test)]
fn session(kind: GameKind, level: u8) -> GameSession {
    GameSession {
        kind,
        level,
        score: 0,
        lives: 3,
        paused: false,
        finished: false,
        won: false,
        status: String::new(),
    }
}

#[test]
fn only_winning_advances_the_played_game_and_replay_keeps_records() {
    for kind in GameKind::ALL.iter().copied().filter(|k| k.is_adventure()) {
        let mut save = SaveData::default();
        let mut game = session(kind, 1);
        let i = kind.index();
        game.score = 300;
        record(&game, &mut save);
        assert_eq!(save.unlocked_levels[i], 1);
        game.won = true;
        game.score = 200;
        record(&game, &mut save);
        assert_eq!(save.high_scores[i], 300);
        assert_eq!(save.unlocked_levels[i], 2);
        assert_eq!(save.high_scores.iter().sum::<u32>(), 300);
        game.level = kind.max_level();
        record(&game, &mut save);
        assert_eq!(save.unlocked_levels[i], game.level);
    }
}
