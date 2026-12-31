//! 风铃群岛的冒险故事，共用开场、输入和关卡进度。计时单位为 60 Hz 固定帧。
mod brawl;
mod dive;
mod dragon;
mod escort;
mod glide;
mod journey;
mod knight;
mod mage;
mod mine;
mod ninja;
mod paint;
mod ruins;
mod spirits;
mod view;

use super::model::{GameKind, GameSession, Goals, SaveData, TapBuffer};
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
    Journey(Box<journey::Journey>),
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
    taps: [TapBuffer; 2],
    frame: u32,
    lucky: bool,
    gift: Option<(&'static str, u32)>,
    #[cfg(feature = "devtools")]
    touring: bool,
}

impl Stage {
    fn new(kind: GameKind, level: u8) -> Self {
        let game = match kind {
            GameKind::Escort => Game::Escort(escort::Escort::new(level)),
            GameKind::Ninja => Game::Ninja(ninja::Ninja::new(level)),
            GameKind::Knight => Game::Knight(knight::Knight::new(level)),
            GameKind::Journey => Game::Journey(Box::new(journey::Journey::new(level))),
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
            taps: default(),
            frame: 0,
            lucky: rand::random::<f32>() < 0.35,
            gift: None,
            #[cfg(feature = "devtools")]
            touring: false,
        }
    }

    #[cfg(feature = "devtools")]
    pub(super) fn tour_until(&mut self, percent: u8, session: &GameSession) -> bool {
        let Game::Journey(g) = &self.game else {
            panic!("西游试玩需要冒险场景")
        };
        assert!(
            g.ticks < 4800 && !g.shopping,
            "第 {} 关停在 {}，目标 {}/{}",
            session.level,
            g.pos,
            g.collected,
            g.total
        );
        self.touring = !session.finished
            && (percent == 100 || g.pos.x < g.finish() * f32::from(percent) * 0.01);
        if session.finished {
            eprintln!(
                "西游试玩 {:02} {} 通过={} 帧={} 血={} 伤={} 目标={}/{} 宝箱={} 奇遇={} 得分={}",
                session.level,
                g.route.name,
                session.won,
                g.ticks,
                g.hp,
                g.damage,
                g.collected,
                g.total,
                g.treasure,
                g.fortunes,
                session.score
            );
            assert!(session.won && g.treasure);
        }
        self.touring
    }

    pub(super) fn goals(&self, s: &GameSession) -> Goals {
        let clean = ("无伤通关", s.won && s.lives == 3);
        let (skill, mastery) = match &self.game {
            Game::Escort(g) => (("连灭三蜂", g.best_chain >= 3), ("反弹蜂刺", g.reflected)),
            Game::Knight(g) => (("精准格挡", g.precise), clean),
            Game::Journey(g) => return g.goals(s.won),
            Game::Mine(g) => (
                ("连收三颗", g.shields > 0),
                ("宝石全收", g.gems as usize == g.obstacles.len()),
            ),
            Game::Ruins(g) => (("5秒连铃", g.chained), clean),
            Game::Spirits(g) => (("反弹重击", g.countered), ("三色合击", g.combined)),
            Game::Paint(g) => (("抢下光圈", g.captured), ("发动泼墨", g.splashed)),
            Game::Dive(g) => (
                ("收气泡", g.bubbles.len() < 2),
                if s.level >= 4 {
                    ("采到珍珠", g.pearl.is_none())
                } else {
                    ("余氧过半", s.won && g.air >= dive::AIR / 2)
                },
            ),
            Game::Glide(g) => (
                ("连续三环", g.best_streak >= 3),
                ("三次正中", g.perfect >= 3),
            ),
            Game::Brawl(g) => (
                ("终结拳", g.finished_combo),
                ("不掉出场", s.won && s.lives == 3),
            ),
            Game::Ninja(g) => (
                ("未被发现", s.won && s.lives == 3),
                ("不用隐身", s.won && !g.used_smoke),
            ),
            Game::Mage(g) => (("引爆雷阵", g.detonated), clean),
            Game::Dragon(g) => (
                ("首击破笼", g.first_rescue == Some(true)),
                ("15秒救援", s.won && self.frame <= 15 * 60),
            ),
        };
        Goals::new(s.won, skill, mastery)
    }

    fn tick(&mut self, session: &mut GameSession) -> Option<SfxKind> {
        self.frame += 1;
        let mut input = self.controls;
        #[cfg(feature = "devtools")]
        if self.touring
            && let Game::Journey(g) = &self.game
        {
            input = g.play_input(true);
        }
        // 物理步先减冷却再判定。只缓存瞬时动作，回合选择和持续移动直接传递。
        let ready = match &self.game {
            Game::Escort(g) => (g.reload <= 1, g.shield <= 1),
            Game::Knight(g) => (g.sword <= 1 && g.block <= 24 && g.hurt <= 1, g.block <= 1),
            Game::Mine(g) => (g.jump <= 1 && g.drill <= 23, g.drill <= 1),
            Game::Ruins(g) => (g.swing <= 1, g.dash <= 1),
            Game::Dive(g) => (true, g.pulse <= 1),
            Game::Glide(g) => (true, g.dash <= 1),
            Game::Dragon(g) => (true, g.breath <= 1),
            Game::Paint(g) => (g.robots[0].spray <= 1, g.robots[0].charge == paint::FULL),
            Game::Mage(g) => (g.reload <= 1, g.freeze <= 1),
            Game::Brawl(g) => {
                let free = g.reset == 0 && g.impact <= 19 && g.fighters[0].stunned == 0;
                (free && g.fighters[0].fist <= 1, free)
            }
            Game::Ninja(_) | Game::Spirits(_) | Game::Journey(_) => (true, true),
        };
        input.primary = self.taps[0].take(input.primary, ready.0);
        input.secondary = self.taps[1].take(input.secondary, ready.1);
        // 同一渲染帧内的后续固定步只沿用持续按压。
        self.controls = Controls {
            movement: input.movement,
            target: input.target,
            held: input.held,
            ..default()
        };
        let sound = match &mut self.game {
            Game::Escort(game) => game.step(input, session, self.frame),
            Game::Ninja(game) => game.step(input, session, self.frame),
            Game::Knight(game) => game.step(input, session, self.frame),
            Game::Journey(game) => game.step(input, session),
            Game::Mage(game) => game.step(input, session, self.frame),
            Game::Dragon(game) => game.step(input, session, self.frame),
            Game::Ruins(game) => game.step(input, session, self.frame),
            Game::Spirits(game) => game.step(input, session),
            Game::Paint(game) => game.step(input, session, self.frame),
            Game::Mine(game) => game.step(input, session),
            Game::Brawl(game) => game.step(input, session, self.frame),
            Game::Dive(game) => game.step(input, session, self.frame),
            Game::Glide(game) => game.step(input, session),
        };
        if self.lucky
            && !session.finished
            && let Some(name) = self.surprise()
        {
            self.lucky = false;
            self.gift = Some((name, self.frame + 108));
            return Some(SfxKind::Powerup);
        }
        sound
    }

    // 每局只抽一次，等玩家主动达成条件才给奖励。避免高帧率或原地等待刷出奖励。
    fn surprise(&mut self) -> Option<&'static str> {
        Some(match &mut self.game {
            Game::Escort(g) if g.chain >= 2 => {
                g.shield = g.shield.max(334);
                "飞艇援护"
            }
            Game::Knight(g) if g.precise && g.stun > 0 => {
                g.stun += 27;
                "破绽延长"
            }
            Game::Mine(g) if g.gems >= 2 && !g.shield => {
                g.shield = true;
                "赠送护罩"
            }
            Game::Ruins(g) if g.rung > 0 => {
                for f in &mut g.ghosts {
                    f.pos += (f.pos - g.pos).normalize_or(Vec2::X) * 94.;
                    f.pos = f.pos.clamp(Vec2::new(-290., -155.), Vec2::new(290., 155.));
                }
                "钟声退敌"
            }
            Game::Spirits(g) if g.countered && g.hp < spirits::TEAM_HP => {
                g.hp = (g.hp + 8).min(spirits::TEAM_HP);
                "星灵疗愈"
            }
            Game::Paint(g) if g.captured => {
                g.robots[0].charge = paint::FULL;
                "能量全满"
            }
            Game::Dive(g) if g.chests.len() < g.total => {
                g.air = (g.air + 240).min(dive::AIR);
                "补充氧气"
            }
            Game::Glide(g) if g.streak >= 2 => {
                g.dash = if g.dash > 96 { 128 } else { 0 };
                "冲刺焕新"
            }
            Game::Brawl(g) if g.finished_combo => {
                g.fighters[0].damage = g.fighters[0].damage.saturating_sub(36);
                g.fighters[1].stunned = g.fighters[1].stunned.max(35);
                "追击时刻"
            }
            Game::Ninja(g) if g.carrying => {
                g.limit += 3;
                "多走三步"
            }
            Game::Mage(g) if g.detonated => {
                g.mana = 100;
                "法力全满"
            }
            Game::Dragon(g) if g.carried > 0 => {
                g.bats.clear();
                "幼龙驱蝠"
            }
            _ => return None,
        })
    }
}

#[test]
fn lucky_stages_grant_their_bonus_once_and_only_after_the_trigger() {
    let mut g = Stage::new(GameKind::Ninja, 1);
    let mut s = session(GameKind::Ninja, 1);
    g.lucky = true;
    g.tick(&mut s);
    assert!(g.gift.is_none());
    let Game::Ninja(n) = &mut g.game else {
        unreachable!()
    };
    let before = n.limit;
    n.carrying = true;
    for _ in 0..200 {
        g.tick(&mut s);
    }
    let Game::Ninja(n) = &g.game else {
        unreachable!()
    };
    assert_eq!(n.limit, before + 3);
    assert!(!g.lucky);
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
        stage.taps = default();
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
    if stage.frame == 0
        && let Game::Journey(g) = &mut stage.game
    {
        g.coins += save.album.collected() as u16 * 3;
    }
    let sound = stage.tick(&mut session);
    #[cfg(feature = "devtools")]
    if stage.touring {
        // 无头回放仅合并渲染帧。每个物理步重新决策，走和实机相同的输入缓冲和判定。
        for _ in 1..24 {
            if session.finished {
                break;
            }
            stage.tick(&mut session);
        }
    }
    if session.finished {
        save.record_challenge(&session, stage.goals(&session));
        save.store();
    } else if let Some(sound) = sound {
        sfx.write(PlaySfx(sound));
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
fn all_challenges_start_empty_and_fit_the_level_records() {
    let mut levels = 0;
    for kind in GameKind::ALL.iter().copied().filter(|k| k.is_adventure()) {
        for level in 1..=kind.max_level() {
            let goals = Stage::new(kind, level).goals(&session(kind, level));
            assert_eq!(goals.mask, 0);
            assert!(
                goals
                    .names
                    .iter()
                    .all(|name| !name.is_empty() && name.chars().count() <= 5)
            );
            levels += 1;
        }
    }
    assert_eq!(levels + GameKind::Rally.max_level(), 186);
}

#[test]
fn one_buffered_jump_cannot_trigger_twice() {
    let mut buffer = TapBuffer::default();
    assert!(!buffer.take(true, false));
    assert!(buffer.take(false, true));
    assert!(!buffer.take(false, true));
}

#[test]
fn a_tap_before_cooldown_ends_fires_once_but_stale_taps_expire() {
    for (remaining, should_fire) in [(1, true), (5, true), (7, false)] {
        let mut stage = Stage::new(GameKind::Escort, 1);
        let mut s = session(GameKind::Escort, 1);
        if let Game::Escort(g) = &mut stage.game {
            g.shield = remaining;
        }
        stage.controls.secondary = true;
        for _ in 0..7 {
            stage.tick(&mut s);
        }
        let Game::Escort(g) = &stage.game else {
            unreachable!()
        };
        assert_eq!(g.shield > 255, should_fire);
    }
}

#[test]
fn a_single_direction_tap_only_advances_one_ninja_turn() {
    let mut stage = Stage::new(GameKind::Ninja, 1);
    let mut s = session(GameKind::Ninja, 1);
    stage.controls.direction_pressed = IVec2::X;
    for _ in 0..8 {
        stage.tick(&mut s);
    }
    let Game::Ninja(g) = &stage.game else {
        unreachable!()
    };
    assert_eq!(g.turn, 1);
}

#[test]
fn only_winning_advances_the_played_game_and_replay_keeps_records() {
    for kind in GameKind::ALL.iter().copied().filter(|k| k.is_adventure()) {
        let mut save = SaveData::default();
        let mut game = session(kind, 1);
        let i = kind.index();
        game.score = 300;
        save.record_challenge(&game, Goals::new(game.won, ("技巧", true), ("进阶", false)));
        assert_eq!(save.unlocked_levels[i], 1);
        assert_eq!(save.stars[i][0], 0);
        game.won = true;
        game.score = 200;
        save.record_challenge(&game, Goals::new(game.won, ("技巧", true), ("进阶", false)));
        assert_eq!(save.high_scores[i], 300);
        assert_eq!(save.unlocked_levels[i], 2);
        assert_eq!(save.stars[i][0], 3);
        save.record_challenge(&game, Goals::new(true, ("技巧", false), ("进阶", true)));
        assert_eq!(save.stars[i][0], 7);
        assert_eq!(save.stars[i][1], 0);
        assert_eq!(save.high_scores.iter().sum::<u32>(), 300);
        game.level = kind.max_level();
        save.record_challenge(&game, Goals::new(game.won, ("技巧", true), ("进阶", false)));
        assert_eq!(save.unlocked_levels[i], game.level);
    }
}
