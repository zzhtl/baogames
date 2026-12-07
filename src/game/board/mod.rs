//! 棋类大厅共用回合、输入、教学与电脑搜索；合法着法由各棋种决定。
mod ai;
mod chess;
mod go;
mod halma;
mod junqi;
mod lesson;
mod narration;
mod reversi;
mod rules;
#[cfg(test)]
mod tests;
mod view;
mod xiangqi;

use crate::common::audio::{PlaySfx, SfxKind};
use crate::common::input::ActionState;
use crate::common::pixel_canvas::{PixelCanvasConfig, cursor_world};
use crate::common::settings::{InputAction, PlayerSlot};
use crate::game::model::{
    AppState, BoardMode, Difficulty, GameKind, GameSession, GoSize, SaveData,
};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use cozy_chess::Piece;
use lesson::Lesson;
use narration::Line;
pub(super) use narration::speak;
use rules::*;
pub(super) use view::{BoardArt, pulse, render};
use view::{Button, Command};

const PROMOTIONS: [Piece; 4] = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];

struct LessonState {
    number: usize,
    card: &'static Lesson,
    guided: bool,
    solved: bool,
}

#[derive(Resource)]
pub(super) struct BoardStage {
    kind: GameKind,
    mode: BoardMode,
    difficulty: Difficulty,
    pos: Position,
    moves: Vec<Play>,
    selected: Option<Pos>,
    cursor: Pos,
    last: Option<Play>,
    ply: u32,
    lesson: Option<LessonState>,
    result: Option<Outcome>,
    promotion: Option<(Pos, Pos, usize)>,
    computer: Option<Task<Option<Play>>>,
    message: String,
    voice: Option<Line>,
    dirty: bool,
}

impl BoardStage {
    fn new(kind: GameKind, mode: BoardMode, difficulty: Difficulty, go_size: GoSize) -> Self {
        let pos = Position::new(kind, go_size);
        let moves = pos.legal();
        let cursor = if let Game::Go(g) = &pos.game {
            let middle = g.size.lines() / 2;
            Pos(middle, middle)
        } else {
            moves
                .first()
                .and_then(|m| m.from().or(m.to()))
                .unwrap_or(Pos(0, 0))
        };
        let mut stage = Self {
            kind,
            mode,
            difficulty,
            pos,
            moves,
            selected: None,
            cursor,
            last: None,
            ply: 0,
            lesson: None,
            result: None,
            promotion: None,
            computer: None,
            message: String::new(),
            voice: None,
            dirty: true,
        };
        if mode == BoardMode::Learn {
            stage.load_lesson(0);
        }
        stage
    }
    fn load_lesson(&mut self, number: usize) {
        let (card, pos) = lesson::lesson(self.kind, number);
        self.pos = pos;
        self.moves = self.pos.legal();
        self.lesson = Some(LessonState {
            number,
            card,
            guided: number + 1 < lesson::COUNT,
            solved: false,
        });
        self.selected = None;
        self.last = None;
        self.promotion = None;
        self.ply = 0;
        self.cursor = if number + 1 == lesson::COUNT {
            self.moves.first().and_then(|m| m.from().or(m.to()))
        } else {
            card.answer.from().or(card.answer.to())
        }
        .unwrap_or(Pos(0, 0));
        self.message.clear();
        self.voice = Some(Line::Prompt);
        self.dirty = true;
    }
    fn guided_point(&self) -> Option<Pos> {
        let l = self.lesson.as_ref()?;
        if !l.guided || l.solved {
            return None;
        }
        let from = l.card.answer.from();
        if from.is_some() && self.selected != from {
            from
        } else {
            l.card.answer.to()
        }
    }
    fn hint(&mut self) {
        if let Some(l) = self.lesson.as_mut()
            && !l.solved
        {
            l.guided = true;
            self.message = l.card.hint.into();
            self.voice = Some(Line::Hint);
            self.dirty = true;
        }
    }
    #[cfg(feature = "devtools")]
    pub(super) fn progress(&self) -> (u32, Option<(usize, bool)>) {
        (
            self.ply,
            self.lesson.as_ref().map(|l| (l.number + 1, l.solved)),
        )
    }
    #[cfg(feature = "devtools")]
    pub(super) fn go_progress(&self) -> Option<(GoSize, [u32; 2], bool)> {
        if let Game::Go(g) = &self.pos.game {
            Some((g.size, g.captures, g.reviewer().is_some()))
        } else {
            None
        }
    }
    pub(super) fn drawn(&self) -> bool {
        self.result == Some(Outcome::Draw)
    }
    fn go_reviewer(&self) -> Option<Side> {
        if let Game::Go(g) = &self.pos.game {
            g.reviewer()
        } else {
            None
        }
    }
    fn resume_go(&mut self) {
        if let Game::Go(g) = &mut self.pos.game {
            g.resume();
            self.moves = self.pos.legal();
            self.message = "已恢复行棋。".into();
            self.dirty = true;
        }
    }
    fn confirm_go(&mut self) {
        if let Game::Go(g) = &mut self.pos.game {
            if self.mode == BoardMode::Computer
                && let Some(p) = g.disputed_by_computer()
            {
                self.cursor = p;
                self.message = if g.at(p) == Some(Side::Second) {
                    "电脑对光标处的白棋有异议。可取消标记，或继续行棋。"
                } else {
                    "电脑认为光标处的黑棋已死。可标记这块棋，或继续行棋。"
                }
                .into();
            } else {
                g.confirm(self.mode == BoardMode::Local);
                self.result = self.pos.outcome(&self.moves);
            }
            self.dirty = true;
        }
    }
    fn auto_turn(&self) -> bool {
        self.mode == BoardMode::Computer
            && self.pos.turn == Side::Second
            && self.result.is_none()
            && self.go_reviewer().is_none()
    }
    fn side_name(&self, side: Side) -> &'static str {
        match (&self.pos.game, side) {
            (Game::Chess(_), Side::First) => "白方",
            (Game::Chess(_), _) => "黑方",
            (Game::Go(_) | Game::Reversi(_), Side::First) => "黑方",
            (Game::Go(_) | Game::Reversi(_), _) => "白方",
            (_, Side::First) => "红方",
            (Game::Xiangqi(_), _) => "黑方",
            _ => "蓝方",
        }
    }
    fn play(&mut self, mv: Play) -> SfxKind {
        if !self.moves.contains(&mv) {
            self.hint();
            return SfxKind::MenuMove;
        }
        if let Some(l) = &self.lesson
            && !l.card.solves(self.kind, l.number, mv)
        {
            self.hint();
            return SfxKind::MenuMove;
        }
        self.pos.play(mv);
        self.moves = self.pos.legal();
        self.selected = None;
        self.promotion = None;
        self.ply += 1;
        self.last = Some(mv);
        self.message.clear();
        self.dirty = true;
        if let Some(l) = &mut self.lesson {
            l.solved = true;
            self.voice = Some(Line::Success);
            return SfxKind::Match;
        }
        self.result = self.pos.outcome(&self.moves);
        if mv == Play::Pass && self.go_reviewer().is_none() {
            self.message = format!("{}停了一手。", self.side_name(self.pos.turn.other()));
        }
        SfxKind::Place
    }
    fn pick(&mut self, p: Pos) -> SfxKind {
        self.cursor = p;
        self.dirty = true;
        if let Game::Go(g) = &mut self.pos.game
            && g.reviewer().is_some()
        {
            g.toggle_group(p);
            self.message.clear();
            return SfxKind::MenuMove;
        }
        if self.pos.piece(p).is_some_and(|(s, _)| s == self.pos.turn)
            && !matches!(self.pos.game, Game::Go(_) | Game::Reversi(_))
        {
            if self.moves.iter().any(|m| m.from() == Some(p)) {
                if let Some(l) = &self.lesson
                    && l.card.answer.from() != Some(p)
                {
                    self.hint();
                    return SfxKind::MenuMove;
                }
                self.selected = if self.selected == Some(p) {
                    None
                } else {
                    Some(p)
                };
                self.message.clear();
                if self.lesson.is_none()
                    && self.selected.is_some()
                    && let Some((_, label)) = self.pos.piece(p)
                    && !label.is_empty()
                {
                    self.message = format!("已选{label}，点选要走到的位置。");
                }
                return SfxKind::MenuMove;
            }
        } else if let Some(&mv) = self
            .moves
            .iter()
            .find(|m| m.from() == self.selected && m.to() == Some(p))
        {
            if let Play::Promote(a, b, _) = mv {
                self.promotion = Some((a, b, 0));
                return SfxKind::MenuMove;
            }
            return self.play(mv);
        }
        if self.lesson.is_some() {
            self.hint();
        } else {
            self.message = match self.pos.game {
                Game::Go(_) => "这里无法落子，再找一个交叉点。",
                Game::Reversi(_) => "要把对方的棋夹在中间。",
                _ if self.selected.is_none() => "先选一颗能走的己方棋子。",
                _ => "选一个带圆点或描边的位置。",
            }
            .into();
        }
        SfxKind::MenuMove
    }
    fn navigate(&mut self, dx: i8, dy: i8) {
        let (w, h) = self.pos.dimensions();
        let y = (self.cursor.1 + dy).clamp(0, h - 1);
        let x = (self.cursor.0
            + dx * if matches!(self.pos.game, Game::Halma(_)) {
                2
            } else {
                1
            })
        .clamp(0, w - 1);
        if let Some(p) = (0..w)
            .map(|i| Pos(i, y))
            .filter(|&p| self.pos.valid(p))
            .min_by_key(|p| (p.0 - x).abs())
        {
            self.cursor = p;
            self.dirty = true;
        }
    }
}

pub(super) fn setup(commands: &mut Commands, kind: GameKind, save: &SaveData, size: GoSize) {
    commands.insert_resource(BoardStage::new(
        kind,
        save.board_mode,
        save.difficulty,
        size,
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn input(
    mut stage: ResMut<BoardStage>,
    mut session: ResMut<GameSession>,
    actions: Res<ActionState>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    canvas: Res<PixelCanvasConfig>,
    buttons: Query<&Button>,
    mut next: ResMut<NextState<AppState>>,
    mut sfx: MessageWriter<PlaySfx>,
    mut save: ResMut<SaveData>,
    mut menu: ResMut<super::menu::MenuUiState>,
) {
    if session.paused {
        return;
    }
    let mouse_pos = if mouse.just_pressed(MouseButton::Left) {
        windows
            .single()
            .ok()
            .and_then(|w| cursor_world(w, &canvas, w.cursor_position()?))
    } else {
        None
    };
    let clicked =
        mouse_pos.and_then(|p| buttons.iter().find(|b| b.bounds.contains(p)).map(|b| b.cmd));
    let acting_side = stage.go_reviewer().unwrap_or(stage.pos.turn);
    let pressed = |action| {
        actions.just_pressed(PlayerSlot::One, action)
            || (stage.mode == BoardMode::Local
                && acting_side == Side::Second
                && actions.just_pressed(PlayerSlot::Two, action))
    };
    let (primary, secondary, reset) = (
        pressed(InputAction::Primary),
        pressed(InputAction::Secondary),
        pressed(InputAction::Reset),
    );
    let dx = i8::from(pressed(InputAction::Right)) - i8::from(pressed(InputAction::Left));
    let dy = i8::from(pressed(InputAction::Down)) - i8::from(pressed(InputAction::Up));
    if clicked == Some(Command::Back) {
        next.set(AppState::Menu);
        return;
    }
    if stage.go_reviewer().is_some() && (reset || clicked == Some(Command::ResumeGo)) {
        stage.resume_go();
        return;
    }
    if reset || clicked == Some(Command::Reset) {
        if let Some(l) = &stage.lesson {
            let n = l.number;
            stage.load_lesson(n);
        } else {
            next.set(AppState::Playing);
        }
        return;
    }
    if session.finished {
        return;
    }
    if let Some(l) = &stage.lesson {
        let number = l.number;
        if clicked == Some(Command::Previous) && number > 0 {
            stage.load_lesson(number - 1);
            return;
        }
        if l.solved {
            if primary || clicked == Some(Command::Next) {
                if number + 1 < lesson::COUNT {
                    stage.load_lesson(number + 1);
                } else {
                    if stage.kind == GameKind::Go {
                        menu.go_size = GoSize::Nine;
                    }
                    save.board_mode = BoardMode::Computer;
                    save.difficulty = Difficulty::Easy;
                    save.store();
                    next.set(AppState::Playing);
                }
            }
            return;
        }
        if secondary || clicked == Some(Command::Hint) {
            stage.hint();
            return;
        }
    }
    let sound = if stage.go_reviewer().is_some()
        && (secondary || clicked == Some(Command::ConfirmGo))
    {
        stage.confirm_go();
        SfxKind::MenuConfirm
    } else if stage.auto_turn() {
        if let Some(task) = &mut stage.computer {
            let Some(answer) = block_on(poll_once(task)) else {
                return;
            };
            stage.computer = None;
            let Some(mv) = answer else {
                return;
            };
            stage.play(mv)
        } else {
            let pos = stage.pos.clone();
            let level = stage.difficulty;
            stage.computer = Some(
                AsyncComputeTaskPool::get()
                    .spawn(async move { ai::choose(&pos, level, &mut rand::thread_rng()) }),
            );
            return;
        }
    } else if let Some((a, b, idx)) = stage.promotion {
        if secondary {
            stage.promotion = None;
            stage.dirty = true;
            return;
        }
        let index = (idx as i8 + dx + dy * 2).rem_euclid(4) as usize;
        if index != idx {
            stage.promotion = Some((a, b, index));
            stage.dirty = true;
        }
        let piece = match clicked {
            Some(Command::Promote(p)) => p,
            _ if primary => PROMOTIONS[index],
            _ => return,
        };
        stage.play(Play::Promote(a, b, piece))
    } else if (secondary || clicked == Some(Command::Pass)) && stage.moves.contains(&Play::Pass) {
        stage.play(Play::Pass)
    } else {
        if secondary {
            stage.selected = None;
            stage.dirty = true;
            return;
        }
        if dx != 0 || dy != 0 {
            stage.navigate(dx, dy);
        }
        let pick = mouse_pos
            .and_then(|p| view::cell_at(&stage.pos, p))
            .or_else(|| primary.then_some(stage.cursor));
        let Some(p) = pick else {
            return;
        };
        stage.pick(p)
    };
    sfx.write(PlaySfx(sound));
    if let Some(result) = stage.result {
        session.finished = true;
        session.won =
            matches!(result,Outcome::Win(s) if s==Side::First || stage.mode==BoardMode::Local);
    }
}
