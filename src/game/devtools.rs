//! 无头截图驱动（dev-only，需要 `--features devtools`）。
//!
//! 这台开发机没有显示器，而「界面好不好看」只能看图判断。所以用 Xvfb + lavapipe
//! 软件 Vulkan 把游戏真的跑起来，按脚本注入输入，再把画面存成 PNG。
//!
//! 两条原则：
//!
//! * **输入写 `ButtonInput<KeyCode>` 而不是 `ActionState`**。后者每帧被
//!   `update_action_state` 无条件覆写，且字段是私有的；写键盘则会走完整的
//!   bindings → ActionState 链路，边沿检测天然正确，还顺带验证了键位映射。
//! * **按帧计时，不按秒**。lavapipe 只有 5~15 FPS，用秒完全不可复现。
//!
//! 只抓窗口。大厅与游戏都保留原生分辨率；游戏截图只裁掉黑边，不再降采样。
//! 模拟时间固定为每帧 1/60 秒，预览、倒计时与路线执行可复现。

use bevy::app::AppExit;
use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use std::path::PathBuf;

use crate::common::input::ActionInputSet;
use crate::common::settings::{InputAction, InputBindings, PlayerSlot};
use crate::common::settings::DisplayMode;

use super::model::{
    AgeTier, AppState, BoardMode, Difficulty, GameKind, GameSession, GoSize, SaveData, SelectedGame,
};

/// 截图落盘是异步的，拍完要留几帧给它写完。
const SHOT_SETTLE: u32 = 6;

enum Step {
    Press(InputAction),
    Release(InputAction),
    Click(Vec2),
    ClickWorld(Vec2),
    RightClick,
    ReleaseMouse,
    Key(KeyCode, bool),
    CheckSelection(GameKind),
    CheckLevel(u8),
    CheckCrates {
        total: usize,
        delivered: usize,
    },
    WalkMaze {
        to_key: bool,
    },
    CheckMaze {
        has_key: bool,
    },
    CheckBoard(u32, Option<(usize, bool)>),
    CheckGo(GoSize, [u32; 2], bool),
    CheckBoardMode(BoardMode, Difficulty),
    CheckAge { toggled: bool },
    CheckState(AppState),
    CheckPaused(bool),
    CheckMine,
    JourneyUntil(u8),
    CheckRespawn,
    CheckBomb {
        lit: usize,
        joined: bool,
    },
    CheckBombWalk,
    CheckBombFire,
    LinkPair,
    CheckLinkPairs(usize),
    SwapBubbles,
    CheckSwapped(u8, u8),
    ClickSudokuBlank,
    CheckSudokuDigit(u8),
    CheckMusicIncrease,
    SetAge(AgeTier),
    SetDisplay(DisplayMode),
    SetDpi(Option<f32>),
    CheckResult { won: bool },
    CheckSessionLevel(u8),
    /// 等 n 帧。
    Wait(u32),
    /// 跳过菜单导航直接进关（菜单导航本身另有场景覆盖）。
    EnterGame(GameKind, u8),
    /// 直接写 `GameSession`，用于截结算画面。
    ForceResult { won: bool },
    /// 回菜单。`setup_menu` 会把页面 / 焦点复位，所以这也是场景之间的清场手段。
    ToMenu,
    Shot(&'static str),
}

#[derive(Default)]
struct Script(Vec<Step>);

impl Script {
    fn click_world(mut self, x: f32, y: f32) -> Self {
        self.0.extend([Step::ClickWorld(Vec2::new(x, y)), Step::Wait(1), Step::ReleaseMouse, Step::Wait(3)]);
        self
    }

    fn go_point(self, x: i8, y: i8) -> Self {
        // 标准盘首尾交叉点相距 344 个世界单位，中间有 18 个间隔。
        self.click_world(
            -291.0 + f32::from(x) * 344.0 / 18.0,
            172.0 - f32::from(y) * 344.0 / 18.0,
        )
    }

    fn click(mut self, x: f32, y: f32) -> Self {
        self.0.extend([Step::Click(Vec2::new(x, y)), Step::Wait(1), Step::ReleaseMouse, Step::Wait(3)]);
        self
    }

    fn key(mut self, key: KeyCode) -> Self {
        self.0.extend([Step::Key(key, true), Step::Wait(1), Step::Key(key, false), Step::Wait(3)]);
        self
    }

    fn tap(mut self, action: InputAction) -> Self {
        self.0.push(Step::Press(action));
        self.0.push(Step::Wait(1));
        self.0.push(Step::Release(action));
        self.0.push(Step::Wait(2));
        self
    }

    fn wait(mut self, frames: u32) -> Self {
        self.0.push(Step::Wait(frames));
        self
    }

    fn enter(mut self, kind: GameKind, level: u8) -> Self {
        self.0.push(Step::EnterGame(kind, level));
        self.0.push(Step::Wait(2));
        self
    }

    fn result(mut self, won: bool) -> Self {
        self.0.push(Step::ForceResult { won });
        self.0.push(Step::Wait(4));
        self
    }

    fn goto_menu(mut self) -> Self {
        self.0.push(Step::ToMenu);
        self.0.push(Step::Wait(4));
        self
    }

    fn shot(mut self, name: &'static str) -> Self {
        self.0.push(Step::Shot(name));
        self
    }
}

/// 每个游戏进关后稳定下来需要的帧数（含开场演出）。
const SETTLE_IN_GAME: u32 = 45;

fn game_scene(kind: GameKind, name: &'static str) -> Script {
    Script::default()
        .goto_menu()
        .enter(kind, 1)
        .wait(SETTLE_IN_GAME)
        .shot(name)
}

fn training_scene(kind: GameKind, age: AgeTier, name: &'static str) -> Script {
    let mut script = Script::default().goto_menu();
    script.0.push(Step::SetAge(age));
    script.enter(kind, if age.is_junior() { 1 } else { 10 }).wait(6)
        .click_world(0.0, -120.0).wait(8).shot(name)
}

fn board_menu(kind: GameKind) -> Script {
    let slot = kind.index() - GameKind::Xiangqi.index();
    Script::default()
        .goto_menu()
        .wait(4)
        .click(330.0, 218.0)
        .click(
            120.0 + (slot % 2) as f32 * 380.0,
            280.0 + (slot / 2) as f32 * 96.0,
        )
}

const BOARD_SCENES: &[(&str, GameKind)] = &[
    ("board_xiangqi", GameKind::Xiangqi),
    ("board_go", GameKind::Go),
    ("board_junqi", GameKind::Junqi),
    ("board_chess", GameKind::Chess),
    ("board_halma", GameKind::ChineseCheckers),
    ("board_reversi", GameKind::Reversi),
];

fn script_for(scene: &str) -> Option<Script> {
    if let Some(&(name, kind)) = BOARD_SCENES.iter().find(|(name, _)| *name == scene) {
        let mut s = board_menu(kind).click(1150.0, 408.0);
        if kind == GameKind::Go {
            s = s.click(990.0, 454.0);
        }
        s = s.click(1000.0, 568.0).wait(5);
        if kind == GameKind::Go {
            s.0.push(Step::CheckGo(GoSize::Nineteen, [0, 0], false));
            s = s
                .go_point(3, 15)
                .go_point(15, 3)
                .go_point(15, 15)
                .go_point(3, 3)
                .go_point(5, 2)
                .go_point(2, 5)
                .go_point(3, 9)
                .go_point(14, 5);
        }
        s.0.push(Step::CheckSelection(kind));
        s.0.push(Step::CheckBoard(
            if kind == GameKind::Go { 8 } else { 0 },
            None,
        ));
        return Some(s.shot(name));
    }
    let s = match scene {
        "board_menu" => board_menu(GameKind::ChineseCheckers)
            .click(1020.0, 408.0)
            .click(1074.0, 498.0)
            .shot("board_menu"),
        "board_lesson" => {
            let mut s = board_menu(GameKind::Go)
                .click(896.0, 408.0)
                .click(1000.0, 568.0)
                .wait(5)
                .click_world(-119.0, 43.0);
            s.0.push(Step::CheckBoard(0, Some((1, false))));
            s = s
                .click_world(-119.0, 0.0)
                .click_world(226.0, -70.0)
                .shot("board_lesson")
                .click_world(-119.0, -43.0);
            s.0.push(Step::CheckBoard(1, Some((2, true))));
            s = s
                .tap(InputAction::Reset)
                .click_world(-119.0, -43.0)
                .click_world(226.0, -70.0)
                .click_world(-119.0, -43.0)
                .click_world(226.0, -70.0)
                .click_world(-119.0, -43.0);
            s.0.push(Step::CheckBoard(1, Some((4, true))));
            s = s.click_world(226.0, -70.0).wait(8);
            s.0.push(Step::CheckBoardMode(BoardMode::Computer, Difficulty::Easy));
            s.0.push(Step::CheckGo(GoSize::Nine, [0, 0], false));
            s.0.push(Step::CheckBoard(0, None));
            s
        }
        "board_computer" => {
            let mut s = board_menu(GameKind::Chess).click(1020.0, 408.0);
            for (i, level) in Difficulty::ALL.into_iter().enumerate() {
                s = s.click(890.0 + i as f32 * 92.0, 498.0);
                s.0.push(Step::CheckBoardMode(BoardMode::Computer, level));
            }
            s = s
                .click(1000.0, 568.0)
                .wait(6)
                .tap(InputAction::Start)
                .click_world(-96.0, -115.0)
                .click_world(-96.0, -23.0);
            s.0.push(Step::CheckBoard(0, None));
            s = s
                .tap(InputAction::Start)
                .click_world(-96.0, -115.0)
                .click_world(-96.0, -23.0)
                .wait(100);
            s.0.push(Step::CheckBoard(2, None));
            s.shot("board_computer")
        }
        "board_go_ai" => {
            let mut s = board_menu(GameKind::Go)
                .click(1020.0, 408.0)
                .click(990.0, 454.0)
                .click(1175.0, 507.0)
                .click(1000.0, 568.0)
                .wait(7)
                .go_point(15, 3)
                .wait(110);
            s.0.push(Step::CheckBoardMode(
                BoardMode::Computer,
                Difficulty::Expert,
            ));
            s.0.push(Step::CheckGo(GoSize::Nineteen, [0, 0], false));
            s.0.push(Step::CheckBoard(2, None));
            s = s
                .shot("board_go_ai")
                .tap(InputAction::Back)
                .wait(5)
                .click(1020.0, 408.0)
                .tap(InputAction::Down)
                .tap(InputAction::Right)
                .tap(InputAction::Primary)
                .wait(6);
            s.0.push(Step::CheckGo(GoSize::Nine, [0, 0], false));
            s
        }
        "board_result" => {
            let mut s = board_menu(GameKind::Go)
                .click(1150.0, 408.0)
                .click(990.0, 454.0)
                .click(1000.0, 568.0)
                .wait(6)
                .go_point(0, 2)
                .go_point(0, 0)
                .go_point(1, 2)
                .go_point(1, 0)
                .go_point(2, 2)
                .go_point(18, 18)
                .go_point(2, 1)
                .tap(InputAction::Secondary)
                .go_point(2, 0)
                .click_world(226.0, -155.0)
                .click_world(226.0, -155.0);
            s.0.push(Step::CheckGo(GoSize::Nineteen, [0, 0], true));
            s = s.go_point(0, 0).tap(InputAction::Reset);
            s.0.push(Step::CheckGo(GoSize::Nineteen, [0, 0], false));
            s = s
                .tap(InputAction::Secondary)
                .tap(InputAction::Secondary)
                .go_point(1, 0)
                .click_world(226.0, -102.0);
            s.0.push(Step::CheckGo(GoSize::Nineteen, [0, 0], true));
            s = s.click_world(226.0, -102.0);
            s.0.push(Step::CheckResult { won: true });
            s = s
                .shot("board_result")
                .click_world(226.0, -70.0)
                .wait(6)
                .go_point(17, 18)
                .go_point(18, 18)
                .go_point(18, 17);
            s.0.push(Step::CheckGo(GoSize::Nineteen, [1, 0], false));
            s
        }

        "game_pointer_flow" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Sokoban, 1)
                .wait(4)
                .click_world(-73.0, -20.0)
                .click_world(305.0, 42.0)
                .click_world(-27.0, 234.0);
            s.0.push(Step::CheckPaused(true));
            s = s
                .shot("game_pointer_flow")
                .click_world(-73.0, -20.0)
                .click_world(91.0, -56.0);
            s.0.push(Step::CheckPaused(false));
            s = s.click_world(-73.0, -20.0).click_world(0.0, -20.0);
            s.0.push(Step::CheckSessionLevel(1));
            s = s.click_world(73.0, -20.0);
            s.0.push(Step::CheckResult { won: true });
            s = s.click_world(91.0, -56.0).wait(5);
            // 第二关向上推两次就过。第一次按住约四分之一秒，只能走一步。
            s.0.extend([
                Step::CheckSessionLevel(2),
                Step::Key(KeyCode::ArrowUp, true),
                Step::Wait(14),
                Step::Key(KeyCode::ArrowUp, false),
                Step::Wait(3),
                Step::CheckSessionLevel(2),
            ]);
            s = s.key(KeyCode::ArrowUp);
            s.0.push(Step::CheckResult { won: true });
            s = s.click_world(91.0, -56.0).wait(5);
            s.0.push(Step::CheckSessionLevel(3));
            s = s.click_world(-103.0, 234.0);
            s.0.push(Step::CheckState(AppState::Menu));
            s = s
                .enter(GameKind::Escort, 1)
                .wait(5)
                .key(KeyCode::Escape);
            s.0.push(Step::CheckState(AppState::Menu));
            s
        }
        "game_respawn" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::SuperMario, 3)
                .wait(5);
            // 只往右走，不跳，确实从第一道缺口掉下去。
            s.0.push(Step::Press(InputAction::Right));
            s = s.wait(220);
            s.0.push(Step::Release(InputAction::Right));
            s = s.wait(125);
            s.0.push(Step::CheckRespawn);
            s.shot("game_respawn")
        }
        "story_soko_delivery" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            s = s.enter(GameKind::Sokoban, 3).wait(4);
            for _ in 0..4 {
                s = s.tap(InputAction::Right);
            }
            s.0.push(Step::CheckCrates {
                total: 2,
                delivered: 1,
            });
            s = s.tap(InputAction::Secondary);
            s.0.push(Step::CheckCrates {
                total: 2,
                delivered: 0,
            });
            s = s
                .tap(InputAction::Right)
                .wait(14)
                .shot("story_soko_delivery");
            s.0.push(Step::CheckCrates {
                total: 2,
                delivered: 1,
            });
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "story_soko_win" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Sokoban, 1)
                .wait(4);
            for _ in 0..3 {
                s = s.tap(InputAction::Right);
            }
            s.0.push(Step::CheckResult { won: true });
            s.wait(6).shot("story_soko_win")
        }
        "story_maze_key" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s = s.enter(GameKind::MazeRun, 4).wait(5);
            s.0.push(Step::CheckMaze { has_key: false });
            s.0.push(Step::WalkMaze { to_key: true });
            s = s.wait(6);
            s.0.push(Step::CheckMaze { has_key: true });
            s = s.shot("story_maze_key");
            s.0.push(Step::WalkMaze { to_key: false });
            s = s.wait(3);
            s.0.push(Step::CheckResult { won: true });
            s
        }
        "story_maze_switches" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s.enter(GameKind::MazeRun, 8)
                .wait(12)
                .shot("story_maze_switches")
        }
        "story_maze_fog" => {
            let mut s = Script::default().goto_menu();
            s.0.extend([Step::SetAge(AgeTier::Senior), Step::SetDpi(Some(2.0))]);
            s = s
                .enter(GameKind::MazeRun, 7)
                .wait(5)
                .tap(InputAction::Right)
                .tap(InputAction::Down)
                .wait(4);
            s.0.push(Step::CheckMaze { has_key: false });
            s = s.shot("story_maze_fog").goto_menu();
            s.0.extend([Step::SetDpi(None), Step::SetAge(AgeTier::Junior)]);
            s
        }
        "story_linkup" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            s = s.enter(GameKind::LinkUp, 10).wait(5).click_world(0., -237.);
            for left in [29, 28, 27, 26] {
                s.0.extend([Step::LinkPair, Step::Wait(26), Step::CheckLinkPairs(left)]);
            }
            s.shot("story_linkup")
        }
        "story_pattern" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s.enter(GameKind::Pattern, 10)
                .wait(5)
                .click_world(0., -120.)
                .wait(5)
                .shot("story_pattern")
        }
        "story_bomb_solo" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BombMaze, 1)
                .wait(5)
                .click_world(-228., 134.)
                .wait(48)
                .click_world(-228., 134.)
                .click_world(-300., 134.)
                .wait(200)
                .click_world(-192., 134.)
                .wait(75);
            s.0.push(Step::CheckBombFire);
            s = s.shot("story_bomb_solo");
            // 单人耗尽生命后应直接结算，不用再操纵未加入的 P2。
            for _ in 0..4 {
                s = s.tap(InputAction::Primary).wait(252);
            }
            s.0.push(Step::CheckResult { won: false });
            s = s.click_world(91., -56.).wait(6);
            s.0.push(Step::CheckBomb {
                lit: 0,
                joined: false,
            });
            s
        }
        "story_bomb_mouse" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BombMaze, 1)
                .wait(5)
                .click_world(-228., 62.)
                .wait(100);
            s.0.push(Step::CheckBombWalk);
            s.shot("story_bomb_mouse")
        }
        "story_bomb_lamps" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BombMaze, 7)
                .goto_menu()
                .enter(GameKind::BombMaze, 6)
                .wait(6);
            s.0.extend([
                Step::CheckBomb {
                    lit: 0,
                    joined: false,
                },
                Step::Key(KeyCode::ArrowRight, true),
                Step::Wait(63),
                Step::Key(KeyCode::ArrowRight, false),
            ]);
            s = s.click_world(-192., 134.);
            s.0.extend([
                Step::Press(InputAction::Left),
                Step::Wait(57),
                Step::Release(InputAction::Left),
            ]);
            s = s.shot("story_bomb_lamps").wait(110);
            s.0.push(Step::CheckBomb {
                lit: 1,
                joined: false,
            });
            s = s.click_world(268., -154.).wait(4);
            s.0.push(Step::CheckBomb {
                lit: 1,
                joined: true,
            });
            s = s.result(true).click_world(91., -56.).wait(6);
            s.0.extend([
                Step::CheckSessionLevel(7),
                Step::CheckBomb {
                    lit: 0,
                    joined: false,
                },
            ]);
            s = s.key(KeyCode::Numpad1).wait(2);
            s.0.push(Step::CheckBomb {
                lit: 0,
                joined: true,
            });
            s = s.result(false).click_world(91., -56.).wait(6);
            s.0.extend([
                Step::CheckSessionLevel(7),
                Step::CheckBomb {
                    lit: 0,
                    joined: false,
                },
            ]);
            s
        }
        "story_bomb_team" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BombMaze, 8)
                .wait(5)
                .click_world(268., -154.)
                .wait(6);
            s.0.push(Step::CheckBomb {
                lit: 0,
                joined: true,
            });
            s.shot("story_bomb_team")
        }
        "story_bomb_action" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BombMaze, 1)
                .wait(5)
                .tap(InputAction::Primary);
            s.0.extend([
                Step::Press(InputAction::Right),
                Step::Wait(24),
                Step::Release(InputAction::Right),
            ]);
            s.wait(5).shot("story_bomb_action")
        }
        "menu_library" => Script::default().goto_menu().wait(6).shot("menu_library"),
        // 动作一：卡带墙 → 选关焦点
        "menu_stage" => Script::default()
            .goto_menu()
            .wait(4)
            .tap(InputAction::Primary)
            .wait(4)
            .shot("menu_stage"),
        // 动作二：卡带墙 → 系统设置
        "menu_settings" => Script::default()
            .goto_menu()
            .wait(4)
            .tap(InputAction::Secondary)
            .wait(4)
            .shot("menu_settings"),
        // 设置页第 7 行（下标 6）是「按键配置」
        "menu_controls" => {
            let mut s = Script::default()
                .goto_menu()
                .wait(4)
                .tap(InputAction::Secondary)
                .wait(4);
            for _ in 0..6 {
                s = s.tap(InputAction::Down);
            }
            s.tap(InputAction::Primary).wait(4).shot("menu_controls")
        }
        "menu_puzzle" => {
            let mut s = Script::default().goto_menu().wait(6)
                .click(240.0, 218.0).click(120.0, 380.0);
            s.0.push(Step::CheckSelection(GameKind::Sudoku));
            s.shot("menu_puzzle")
        }
        "menu_mouse_stage" => {
            let mut s = Script::default().enter(GameKind::Tank, 3).goto_menu().wait(6)
                .click(1000.0, 438.0);
            s.0.push(Step::CheckLevel(2));
            s.shot("menu_mouse_stage")
        }
        "menu_mouse_age" => {
            let mut s = Script::default().goto_menu().wait(6).click(240.0, 218.0);
            // 切换两次必须回到原年龄档；不用依赖已有截图存档的年龄值。
            s = s.click(1050.0, 494.0);
            s.0.push(Step::CheckAge { toggled: true });
            s = s.click(1050.0, 494.0);
            s.0.push(Step::CheckAge { toggled: false });
            s.shot("menu_mouse_age")
        }
        "menu_mouse_play" => {
            let mut s = Script::default().goto_menu().wait(6).click(100.0, 218.0)
                .click(120.0, 380.0).click(1000.0, 566.0).wait(20);
            s.0.push(Step::CheckSelection(GameKind::Escort));
            s.0.push(Step::CheckState(AppState::Playing));
            s = s.tap(InputAction::Back).wait(6);
            s.0.push(Step::CheckState(AppState::Menu));
            s.shot("menu_mouse_play")
        }
        "menu_keyboard" => {
            let mut s = Script::default().goto_menu().wait(6).click(100.0, 218.0)
                .click(120.0, 280.0).key(KeyCode::Tab).key(KeyCode::ArrowRight);
            s.0.push(Step::CheckSelection(GameKind::Stroop));
            s.shot("menu_keyboard")
        }
        "menu_capture" => Script::default().goto_menu().wait(6)
            .click(1140.0, 44.0).click(600.0, 527.0).click(800.0, 178.0)
            .wait(4).shot("menu_capture"),
        "menu_mouse_settings" => {
            let mut s = Script::default().goto_menu().wait(6)
                .click(1140.0, 44.0).click(1194.0, 399.0);
            s.0.push(Step::CheckMusicIncrease);
            s.shot("menu_mouse_settings")
        }
        "game_tank" => Script::default()
            .goto_menu()
            .enter(GameKind::Tank, 1)
            .wait(4)
            .click_world(-120.0, -46.0)
            .wait(208)
            .tap(InputAction::Primary)
            .wait(12)
            .shot("game_tank"),
        "collection_tank_mode" => game_scene(GameKind::Tank, "collection_tank_mode"),
        "collection_cards" => Script::default()
            .goto_menu()
            .enter(GameKind::MemoryMatch, 10)
            .wait(125)
            .tap(InputAction::Primary)
            .wait(12)
            .shot("collection_cards"),
        "collection_sudoku" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            s.enter(GameKind::Sudoku, 10)
                .wait(9)
                .shot("collection_sudoku")
        }
        "collection_links" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            s.enter(GameKind::LinkUp, 10)
                .wait(9)
                .shot("collection_links")
        }
        "collection_cave" => Script::default()
            .goto_menu()
            .enter(GameKind::SuperMario, 2)
            .wait(20)
            .shot("collection_cave"),
        "collection_clouds" => Script::default()
            .goto_menu()
            .enter(GameKind::SuperMario, 3)
            .wait(20)
            .shot("collection_clouds"),
        "collection_castle" => Script::default()
            .goto_menu()
            .enter(GameKind::SuperMario, 4)
            .wait(20)
            .shot("collection_castle"),
        "collection_ranger" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Contra, 2)
                .wait(20);
            s.0.extend([
                Step::Press(InputAction::Down),
                Step::Wait(8),
            ]);
            s = s.shot("collection_ranger");
            s.0.push(Step::Release(InputAction::Down));
            s
        }
        "collection_bubbles" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::BubbleBobble, 10)
                .wait(5);
            s.0.push(Step::SwapBubbles);
            s.wait(4)
                .click_world(-62., 142.)
                .wait(28)
                .shot("collection_bubbles")
        }
        "collection_intro" => Script::default()
            .goto_menu()
            .enter(GameKind::Balance, 1)
            .wait(8)
            .shot("collection_intro"),
        "collection_mine_jump" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            s = s
                .enter(GameKind::Mine, 1)
                .tap(InputAction::Primary)
                .wait(126)
                .click_world(-180., -110.)
                .wait(17)
                .shot("collection_mine_jump")
                .wait(27);
            s.0.push(Step::CheckMine);
            s = s.tap(InputAction::Start);
            s.0.push(Step::CheckPaused(true));
            s = s.tap(InputAction::Start);
            s.0.push(Step::CheckPaused(false));
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "collection_rally_wide" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            s = s
                .enter(GameKind::Rally, 20)
                .wait(8)
                .tap(InputAction::Primary)
                .wait(36)
                .click_world(301., -237.)
                .wait(45)
                .tap(InputAction::Reset)
                .wait(5)
                .shot("collection_rally_wide");
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "game_bomb_maze" => game_scene(GameKind::BombMaze, "game_bomb_maze"),
        "game_escort" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Escort, 6)
                .tap(InputAction::Primary)
                .wait(122);
            s.0.push(Step::Press(InputAction::Primary));
            s = s
                .wait(18)
                .tap(InputAction::Secondary)
                .wait(6)
                .shot("game_escort");
            s.0.push(Step::Release(InputAction::Primary));
            s
        }
        "collection_mario_acorn" | "collection_mario_carry" | "collection_mario_combo" => {
            let mut s = Script::default().goto_menu().enter(GameKind::SuperMario, 1);
            s.0.extend([
                Step::Press(InputAction::Right),
                Step::Press(InputAction::Primary),
            ]);
            s = match scene {
                "collection_mario_acorn" => s.wait(23).shot("collection_mario_acorn"),
                "collection_mario_carry" => s.wait(75).shot("collection_mario_carry"),
                _ => {
                    s.0.extend([Step::Wait(82), Step::Release(InputAction::Primary)]);
                    s.wait(2)
                        .tap(InputAction::Primary)
                        .wait(43)
                        .shot("collection_mario_combo")
                }
            };
            s.0.extend([
                Step::Release(InputAction::Right),
                Step::Release(InputAction::Primary),
            ]);
            s
        }
        "collection_mario_fire" => {
            let mut s = Script::default().goto_menu().enter(GameKind::SuperMario, 2);
            s.0.push(Step::ClickWorld(Vec2::new(260., -180.)));
            s = s.wait(150).shot("collection_mario_fire");
            s.0.push(Step::ReleaseMouse);
            s
        }
        "game_super_mario" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::SuperMario, 1)
                .wait(12);
            s.0.extend([
                Step::Press(InputAction::Right),
                Step::Press(InputAction::Primary),
                Step::Wait(54),
                Step::Press(InputAction::Secondary),
                Step::Wait(15),
            ]);
            s = s.shot("game_super_mario");
            s.0.extend([
                Step::Release(InputAction::Right),
                Step::Release(InputAction::Primary),
                Step::Release(InputAction::Secondary),
            ]);
            s
        }
        "game_contra" => game_scene(GameKind::Contra, "game_contra"),
        "game_bubble" => game_scene(GameKind::BubbleBobble, "game_bubble"),
        "game_memory" => game_scene(GameKind::MemoryMatch, "game_memory"),
        "game_sokoban" => game_scene(GameKind::Sokoban, "game_sokoban"),
        "game_mine" => Script::default()
            .goto_menu()
            .enter(GameKind::Mine, 3)
            .tap(InputAction::Primary)
            .wait(126)
            .tap(InputAction::Primary)
            .wait(94)
            .tap(InputAction::Secondary)
            .wait(94)
            .tap(InputAction::Primary)
            .wait(5)
            .tap(InputAction::Secondary)
            .wait(8)
            .shot("game_mine"),
        "game_dive" => Script::default()
            .goto_menu()
            .enter(GameKind::Dive, 8)
            .tap(InputAction::Primary)
            .wait(35)
            .tap(InputAction::Secondary)
            .wait(8)
            .shot("game_dive"),
        "game_glide" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Glide, 7)
                .tap(InputAction::Primary)
                .wait(35);
            s.0.extend([
                Step::Press(InputAction::Primary),
                Step::Wait(37),
                Step::Release(InputAction::Primary),
            ]);
            s.wait(28)
                .tap(InputAction::Secondary)
                .wait(5)
                .shot("game_glide")
        }
        "game_brawl" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Brawl, 6)
                .tap(InputAction::Primary);
            s.0.extend([
                Step::Press(InputAction::Right),
                Step::Wait(34),
                Step::Release(InputAction::Right),
            ]);
            s.tap(InputAction::Primary).wait(3).shot("game_brawl")
        }
        "game_ninja" => Script::default()
            .goto_menu()
            .enter(GameKind::Ninja, 8)
            .click_world(0., -206.)
            .click_world(-207., -138.)
            .shot("game_ninja"),
        "collection_knight_retry" | "collection_knight_lost" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Knight, 6)
                .tap(InputAction::Primary)
                .wait(480);
            s.0.push(Step::CheckResult { won: false });
            if scene == "collection_knight_lost" {
                return Some(s.shot("collection_knight_lost"));
            }
            s = s.tap(InputAction::Start).wait(5);
            s.0.push(Step::CheckSessionLevel(6));
            s.tap(InputAction::Primary)
                .wait(128)
                .shot("collection_knight_retry")
        }
        "game_knight" => Script::default()
            .goto_menu()
            .enter(GameKind::Knight, 6)
            .tap(InputAction::Primary)
            .wait(146)
            .tap(InputAction::Secondary)
            .wait(11)
            .shot("game_knight"),
        "game_mage" => Script::default()
            .goto_menu()
            .enter(GameKind::Mage, 9)
            .tap(InputAction::Primary)
            .wait(128)
            .click_world(-78., -110.)
            .tap(InputAction::Up)
            .tap(InputAction::Up)
            .tap(InputAction::Primary)
            .wait(6)
            .shot("game_mage"),
        "game_dragon" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Dragon, 4)
                .tap(InputAction::Primary);
            for (x, y, t) in [
                (-157., -105., 34),
                (46., 133., 87),
                (-226., 115., 76),
                (-37., 33., 53),
            ] {
                s.0.extend([
                    Step::ClickWorld(Vec2::new(x, y)),
                    Step::Wait(t),
                    Step::ReleaseMouse,
                    Step::Wait(2),
                ]);
            }
            s.tap(InputAction::Secondary).wait(4).shot("game_dragon")
        }
        "menu_classic_page3" => {
            let mut s = Script::default()
                .goto_menu()
                .wait(6)
                .click(100., 218.)
                .click(586., 218.)
                .key(KeyCode::PageDown);
            for (x, y, kind) in [
                (120., 280., GameKind::Ninja),
                (520., 280., GameKind::Knight),
                (120., 380., GameKind::Mage),
                (520., 380., GameKind::Dragon),
                (120., 478., GameKind::Journey),
            ] {
                s = s.click(x, y);
                s.0.push(Step::CheckSelection(kind));
            }
            s.shot("menu_classic_page3")
        }
        "game_journey_wide" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            s = s
                .enter(GameKind::Journey, 30)
                .click_world(0., -197.)
                .click_world(259., 191.)
                .click_world(-246., 43.)
                .click_world(-246., 43.)
                .click_world(245., -177.)
                .tap(InputAction::Start);
            s.0.push(Step::CheckPaused(true));
            s = s.tap(InputAction::Start);
            s.0.push(Step::JourneyUntil(81));
            s = s.shot("game_journey_wide").tap(InputAction::Reset).wait(3);
            s.0.push(Step::CheckSessionLevel(30));
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "game_rally" => Script::default()
            .goto_menu()
            .enter(GameKind::Rally, 1)
            .click_world(0., 160.)
            .wait(58)
            .shot("game_rally"),
        "collection_rally_glide" => Script::default()
            .goto_menu()
            .enter(GameKind::Rally, 1)
            .tap(InputAction::Primary)
            .wait(83)
            .click_world(301., -237.)
            .wait(49)
            .tap(InputAction::Up)
            .shot("collection_rally_glide"),
        "menu_classic_page2" => {
            let mut s = Script::default()
                .goto_menu()
                .wait(6)
                .click(100., 218.)
                .click(586., 218.)
                .click(120., 280.);
            s.0.push(Step::CheckSelection(GameKind::Mine));
            s = s.click(520., 280.);
            s.0.push(Step::CheckSelection(GameKind::Rally));
            for (x, y, kind) in [
                (120., 380., GameKind::Ruins),
                (120., 480., GameKind::Paint),
                (520., 380., GameKind::Spirits),
                (520., 480., GameKind::Dive),
                (120., 568., GameKind::Glide),
                (520., 568., GameKind::Brawl),
            ] {
                s = s.click(x, y);
                s.0.push(Step::CheckSelection(kind));
            }
            s.shot("menu_classic_page2")
        }
        "collection_ninja_win" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Ninja, 1)
                .tap(InputAction::Primary);
            for _ in 0..4 {
                s = s.tap(InputAction::Up);
            }
            // 第六步横穿灯光，前一步开启隐身，经过卷轴后继续走到拱门。
            s = s.tap(InputAction::Right).tap(InputAction::Secondary);
            for _ in 0..7 {
                s = s.tap(InputAction::Right);
            }
            s.0.push(Step::CheckResult { won: true });
            s = s
                .shot("collection_ninja_win")
                .click_world(163., -104.)
                .wait(5);
            s.0.push(Step::CheckSessionLevel(2));
            s
        }
        "collection_dragon_win" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Dragon, 1)
                .click_world(0., -206.);
            for (x, y, t) in [(-157., -105., 35), (-226., 115., 68), (248., -122., 150)] {
                s.0.extend([
                    Step::ClickWorld(Vec2::new(x, y)),
                    Step::Wait(t),
                    Step::ReleaseMouse,
                    Step::Wait(2),
                ]);
            }
            s = s.tap(InputAction::Secondary);
            s.0.extend([
                Step::ClickWorld(Vec2::new(257., 120.)),
                Step::Wait(72),
                Step::ReleaseMouse,
                Step::CheckResult { won: true },
            ]);
            s = s
                .shot("collection_dragon_win")
                .click_world(0., -104.)
                .wait(5);
            s.0.push(Step::CheckSessionLevel(1));
            s
        }
        "collection_dragon_pause" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Dragon, 1)
                .tap(InputAction::Primary)
                .tap(InputAction::Start);
            s.0.push(Step::CheckPaused(true));
            s.shot("collection_dragon_pause")
        }
        "story_ruins" => game_scene(GameKind::Ruins, "story_ruins"),
        "collection_ruins_win" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Ruins, 1)
                .click_world(0., -206.)
                .tap(InputAction::Reset)
                .tap(InputAction::Primary);
            // 从中路敲第一口铃，再走上方绕开石柱，经过第二口铃后下行进门。
            for (x, y, frames) in [
                (0., 0., 85),
                (0., 132., 43),
                (264., 132., 85),
                (264., 0., 44),
            ] {
                s.0.extend([
                    Step::ClickWorld(Vec2::new(x, y)),
                    Step::Wait(frames),
                    Step::ReleaseMouse,
                    Step::Wait(2),
                ]);
            }
            s.0.push(Step::CheckResult { won: true });
            s = s
                .shot("collection_ruins_win")
                .tap(InputAction::Reset)
                .wait(5);
            s.0.push(Step::CheckSessionLevel(1));
            s
        }
        "game_ruins" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Ruins, 3)
                .tap(InputAction::Primary);
            s.0.extend([
                Step::Press(InputAction::Primary),
                Step::Press(InputAction::Down),
                Step::Wait(90),
                Step::Release(InputAction::Down),
                Step::Release(InputAction::Primary),
            ]);
            s.shot("game_ruins")
        }
        "game_spirits" => Script::default()
            .goto_menu()
            .enter(GameKind::Spirits, 10)
            .click_world(0., -206.)
            .click_world(-256., -194.)
            .wait(50)
            .tap(InputAction::Secondary)
            .click_world(-85., -194.)
            .wait(50)
            .tap(InputAction::Secondary)
            .click_world(-256., -194.)
            .wait(50)
            .click_world(85., -194.)
            .wait(5)
            .shot("game_spirits"),
        "collection_spirits_win" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Spirits, 1)
                .tap(InputAction::Primary)
                .click_world(-256., -194.)
                .wait(50)
                .tap(InputAction::Primary)
                .wait(50)
                .tap(InputAction::Primary)
                .wait(50);
            s.0.push(Step::CheckResult { won: true });
            s = s
                .shot("collection_spirits_win")
                .tap(InputAction::Start)
                .wait(5);
            s.0.push(Step::CheckSessionLevel(2));
            s
        }
        "collection_spirits_wide" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            s = s
                .enter(GameKind::Spirits, 10)
                .tap(InputAction::Primary)
                .tap(InputAction::Secondary)
                .tap(InputAction::Primary)
                .wait(50)
                .tap(InputAction::Right)
                .shot("collection_spirits_wide");
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "game_paint" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Paint, 3)
                .tap(InputAction::Primary)
                .tap(InputAction::Start);
            s.0.push(Step::CheckPaused(true));
            s = s.tap(InputAction::Start);
            s.0.extend([
                Step::CheckPaused(false),
                Step::Press(InputAction::Primary),
                Step::Press(InputAction::Right),
                Step::Wait(71),
                Step::Release(InputAction::Right),
                Step::Press(InputAction::Up),
                Step::Wait(32),
                Step::Release(InputAction::Up),
                Step::Release(InputAction::Primary),
            ]);
            s.tap(InputAction::Secondary).wait(8).shot("game_paint")
        }
        "game_schulte" => game_scene(GameKind::Schulte, "game_schulte"),
        "game_stroop" => game_scene(GameKind::Stroop, "game_stroop"),
        "game_sudoku" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s = s.enter(GameKind::Sudoku, 1).wait(5);
            s.0.push(Step::ClickSudokuBlank);
            s = s.click_world(240.0, 66.0);
            s.0.push(Step::CheckSudokuDigit(1));
            s = s.click_world(273.0, -66.0);
            s.0.push(Step::CheckSudokuDigit(0));
            s.shot("game_sudoku")
        }
        "game_sliding" => game_scene(GameKind::Sliding, "game_sliding"),
        "game_maze" => game_scene(GameKind::MazeRun, "game_maze"),
        "game_linkup" => game_scene(GameKind::LinkUp, "game_linkup"),
        "game_simon" => game_scene(GameKind::Simon, "game_simon"),
        "game_spotdiff" => game_scene(GameKind::SpotDiff, "game_spotdiff"),
        "game_pattern_junior" => training_scene(GameKind::Pattern, AgeTier::Junior, "game_pattern_junior"),
        "game_pattern_senior" => training_scene(GameKind::Pattern, AgeTier::Senior, "game_pattern_senior"),
        "game_flash_grid_junior" => training_scene(GameKind::FlashGrid, AgeTier::Junior, "game_flash_grid_junior"),
        "game_flash_grid_senior" => training_scene(GameKind::FlashGrid, AgeTier::Senior, "game_flash_grid_senior"),
        "game_mirror_junior" => training_scene(GameKind::Mirror, AgeTier::Junior, "game_mirror_junior"),
        "game_mirror_senior" => training_scene(GameKind::Mirror, AgeTier::Senior, "game_mirror_senior"),
        "game_reaction_junior" => training_scene(GameKind::GoNoGo, AgeTier::Junior, "game_reaction_junior"),
        "game_reaction_senior" => training_scene(GameKind::GoNoGo, AgeTier::Senior, "game_reaction_senior"),
        "game_balance_junior" => training_scene(GameKind::Balance, AgeTier::Junior, "game_balance_junior"),
        "game_balance_senior" => training_scene(GameKind::Balance, AgeTier::Senior, "game_balance_senior"),
        "game_hanoi_junior" => training_scene(GameKind::Hanoi, AgeTier::Junior, "game_hanoi_junior"),
        "game_hanoi_senior" => training_scene(GameKind::Hanoi, AgeTier::Senior, "game_hanoi_senior"),
        "game_lights_junior" => training_scene(GameKind::LightsOut, AgeTier::Junior, "game_lights_junior"),
        "game_lights_senior" => training_scene(GameKind::LightsOut, AgeTier::Senior, "game_lights_senior"),
        "game_coding_junior" => training_scene(GameKind::Coding, AgeTier::Junior, "game_coding_junior"),
        "game_coding_senior" => training_scene(GameKind::Coding, AgeTier::Senior, "game_coding_senior"),
        "game_rotation_junior" => training_scene(GameKind::Rotation, AgeTier::Junior, "game_rotation_junior"),
        "game_rotation_senior" => training_scene(GameKind::Rotation, AgeTier::Senior, "game_rotation_senior"),
        "game_detective_junior" => training_scene(GameKind::Detective, AgeTier::Junior, "game_detective_junior"),
        "game_detective_senior" => training_scene(GameKind::Detective, AgeTier::Senior, "game_detective_senior"),
        "game_trail_junior" => {
            training_scene(GameKind::StarTrail, AgeTier::Junior, "game_trail_junior")
        }
        "game_trail_senior" => {
            training_scene(GameKind::StarTrail, AgeTier::Senior, "game_trail_senior")
        }
        "game_pipes_junior" => {
            training_scene(GameKind::Pipes, AgeTier::Junior, "game_pipes_junior")
        }
        "game_pipes_senior" => {
            training_scene(GameKind::Pipes, AgeTier::Senior, "game_pipes_senior")
        }
        "game_shells_junior" => {
            training_scene(GameKind::Shells, AgeTier::Junior, "game_shells_junior")
        }
        "game_shells_senior" => {
            training_scene(GameKind::Shells, AgeTier::Senior, "game_shells_senior")
        }
        "game_fish_junior" => {
            training_scene(GameKind::FishFocus, AgeTier::Junior, "game_fish_junior")
        }
        "game_fish_senior" => {
            training_scene(GameKind::FishFocus, AgeTier::Senior, "game_fish_senior")
        }
        "game_sort_junior" => {
            training_scene(GameKind::FruitSort, AgeTier::Junior, "game_sort_junior")
        }
        "game_sort_senior" => {
            training_scene(GameKind::FruitSort, AgeTier::Senior, "game_sort_senior")
        }
        "game_shadows_junior" => {
            training_scene(GameKind::Shadows, AgeTier::Junior, "game_shadows_junior")
        }
        "game_shadows_senior" => {
            training_scene(GameKind::Shadows, AgeTier::Senior, "game_shadows_senior")
        }
        "menu_puzzle_page4" => {
            let mut s = Script::default()
                .goto_menu()
                .click(100., 218.)
                .click(240., 218.)
                .key(KeyCode::PageDown)
                .key(KeyCode::PageDown)
                .click(586., 218.);
            s.0.push(Step::CheckSelection(GameKind::Blocks));
            s = s.shot("menu_puzzle_page4").click(1000., 568.).wait(6);
            s.0.push(Step::CheckState(AppState::Playing));
            s
        }
        "game_blocks_intro" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            s.enter(GameKind::Blocks, 3)
                .wait(5)
                .shot("game_blocks_intro")
        }
        "game_blocks_tall" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s = s
                .enter(GameKind::Blocks, 4)
                .tap(InputAction::Primary)
                .tap(InputAction::Primary)
                .tap(InputAction::Primary)
                .tap(InputAction::Primary)
                .wait(15)
                .shot("game_blocks_tall")
                .tap(InputAction::Start);
            s.0.push(Step::CheckPaused(true));
            s = s.tap(InputAction::Start).tap(InputAction::Reset).wait(5);
            s.0.push(Step::CheckSessionLevel(4));
            s
        }
        "game_blocks_junior" | "game_blocks_win" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s = s
                .enter(GameKind::Blocks, 1)
                .click_world(0., -120.)
                .click_world(13., -35.)
                .click_world(13., 15.)
                .click_world(269., 41.)
                .wait(14);
            if scene == "game_blocks_junior" {
                return Some(s.shot("game_blocks_junior"));
            }
            s = s.click_world(269., -33.);
            s.0.extend([
                Step::RightClick,
                Step::Wait(2),
                Step::ReleaseMouse,
                Step::Wait(2),
            ]);
            s = s.click_world(232., -112.).click_world(195., 41.).wait(62);
            s.0.push(Step::CheckResult { won: true });
            s = s.shot("game_blocks_win").tap(InputAction::Start).wait(5);
            s.0.push(Step::CheckSessionLevel(2));
            s
        }
        "game_blocks_senior" | "game_blocks_wide" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            let wide = scene == "game_blocks_wide";
            if wide {
                s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            }
            s = s.enter(GameKind::Blocks, 10).tap(InputAction::Primary);
            for action in [
                InputAction::Right,
                InputAction::Primary,
                InputAction::Primary,
                InputAction::Down,
                InputAction::Primary,
                InputAction::Primary,
                InputAction::Primary,
                InputAction::Right,
                InputAction::Primary,
                InputAction::Down,
                InputAction::Primary,
                InputAction::Secondary,
                InputAction::Primary,
                InputAction::Primary,
            ] {
                s = s.tap(action);
            }
            s = s.wait(15).shot(if wide {
                "game_blocks_wide"
            } else {
                "game_blocks_senior"
            });
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s
        }
        "menu_puzzle_page2" => {
            let mut s = Script::default().goto_menu().wait(6).click(100.0, 218.0)
                .click(240.0, 218.0).click(586.0, 218.0).click(120.0, 280.0);
            s.0.push(Step::CheckSelection(GameKind::Pattern));
            s.shot("menu_puzzle_page2")
        }
        "menu_puzzle_page3" => {
            let mut s = Script::default().goto_menu().wait(6).click(100.0, 218.0)
                .click(240.0, 218.0).key(KeyCode::PageDown).key(KeyCode::PageDown)
                .click(520.0, 280.0);
            s.0.push(Step::CheckSelection(GameKind::Detective));
            s = s.click(120.0, 376.0);
            s.0.push(Step::CheckSelection(GameKind::StarTrail));
            s = s.click(520.0, 568.0);
            s.0.push(Step::CheckSelection(GameKind::Shadows));
            s = s.shot("menu_puzzle_page3").key(KeyCode::Tab);
            s.0.push(Step::CheckSelection(GameKind::Reversi));
            s
        }
        "game_hanoi_mouse_win" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s = s.enter(GameKind::Hanoi, 1).wait(6).click_world(0.0, -120.0)
                .click_world(-210.0, -20.0).click_world(0.0, -20.0)
                .click_world(-210.0, -20.0).click_world(210.0, -20.0)
                .click_world(0.0, -20.0).click_world(210.0, -20.0).wait(8);
            s.0.push(Step::CheckResult { won: true });
            s = s.shot("game_hanoi_mouse_win").tap(InputAction::Start).wait(8);
            s.0.push(Step::CheckSessionLevel(2));
            s = s.tap(InputAction::Back).wait(6);
            s.0.push(Step::CheckState(AppState::Menu));
            s
        }
        "game_flash_recall" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Junior));
            s.enter(GameKind::FlashGrid, 1).wait(6).click_world(0.0, -120.0)
                .wait(290).shot("game_flash_recall")
        }
        "game_hanoi_wide" | "game_hanoi_hidpi" => {
            let mut s = Script::default().goto_menu();
            s.0.push(Step::SetAge(AgeTier::Senior));
            let name = if scene == "game_hanoi_wide" {
                s.0.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
                "game_hanoi_wide"
            } else {
                s.0.push(Step::SetDpi(Some(2.0)));
                "game_hanoi_hidpi"
            };
            s = s.enter(GameKind::Hanoi, 10).wait(12).click_world(0.0, -120.0).wait(6).shot(name);
            s.0.push(Step::SetDisplay(DisplayMode::Classic4x3));
            s.0.push(Step::SetDpi(None));
            s.wait(6)
        }
        "paused" => Script::default()
            .goto_menu()
            .enter(GameKind::Tank, 1)
            .wait(SETTLE_IN_GAME)
            .tap(InputAction::Start)
            .wait(6)
            .shot("paused"),
        "result_win" => Script::default()
            .goto_menu()
            .enter(GameKind::Tank, 1)
            .wait(20)
            .result(true)
            .wait(6)
            .shot("result_win"),
        "result_lose" => Script::default()
            .goto_menu()
            .enter(GameKind::Tank, 1)
            .wait(20)
            .result(false)
            .wait(6)
            .shot("result_lose"),
        // 回归用：结算瞬间连点开火键，覆盖层必须还在
        "result_spam" => {
            let mut s = Script::default()
                .goto_menu()
                .enter(GameKind::Tank, 1)
                .wait(20)
                .result(false);
            for _ in 0..15 {
                s = s.tap(InputAction::Primary);
            }
            s.shot("result_spam")
        }
        _ => return None,
    };
    Some(s)
}

const COLLECTION_SCENES: &[&str] = &[
    "game_tank",
    "game_super_mario",
    "game_contra",
    "game_bubble",
    "game_memory",
    "game_schulte",
    "game_stroop",
    "game_sudoku",
    "game_sliding",
    "game_linkup",
    "game_simon",
    "game_spotdiff",
    "game_pattern_junior",
    "game_flash_grid_senior",
    "game_mirror_junior",
    "game_reaction_senior",
    "game_balance_senior",
    "game_hanoi_senior",
    "game_lights_junior",
    "game_coding_senior",
    "game_rotation_senior",
    "game_detective_junior",
    "game_trail_junior",
    "game_pipes_senior",
    "game_shells_junior",
    "game_fish_senior",
    "game_sort_senior",
    "game_shadows_senior",
    "game_blocks_senior",
    "menu_classic_page3",
];
const ISLAND_SCENES: &[&str] = &[
    "game_escort",
    "game_mine",
    "game_dive",
    "game_glide",
    "game_brawl",
    "game_ninja",
    "game_knight",
    "game_mage",
    "game_dragon",
    "game_rally",
    "game_ruins",
    "game_spirits",
    "game_paint",
];
const ALL_SCENES: &[&str] = &[
    "menu_library",
    "menu_classic_page2",
    "collection_ninja_win",
    "collection_dragon_win",
    "collection_dragon_pause",
    "collection_knight_lost",
    "story_ruins",
    "game_ruins",
    "game_spirits",
    "game_paint",
    "collection_ruins_win",
    "collection_spirits_win",
    "collection_spirits_wide",
    "game_mine",
    "game_dive",
    "game_glide",
    "game_brawl",
    "game_ninja",
    "game_knight",
    "game_mage",
    "game_dragon",
    "menu_classic_page3",
    "game_rally",
    "game_journey_wide",
    "menu_stage",
    "menu_settings",
    "menu_controls",
    "menu_puzzle",
    "menu_mouse_stage",
    "menu_mouse_age",
    "menu_mouse_play",
    "menu_keyboard",
    "menu_capture",
    "menu_mouse_settings",
    "game_tank",
    "game_bomb_maze",
    "game_escort",
    "game_super_mario",
    "game_contra",
    "game_bubble",
    "game_memory",
    "game_sokoban",
    "game_schulte",
    "game_stroop",
    "game_sudoku",
    "game_sliding",
    "game_maze",
    "game_linkup",
    "game_simon",
    "game_spotdiff",
    "paused",
    "result_win",
    "result_lose",
    "result_spam",
    "menu_puzzle_page2",
    "menu_puzzle_page3",
    "game_pattern_junior",
    "game_pattern_senior",
    "game_flash_grid_junior",
    "game_flash_grid_senior",
    "game_mirror_junior",
    "game_mirror_senior",
    "game_reaction_junior",
    "game_reaction_senior",
    "game_balance_junior",
    "game_balance_senior",
    "game_hanoi_junior",
    "game_hanoi_senior",
    "game_lights_junior",
    "game_lights_senior",
    "game_coding_junior",
    "game_coding_senior",
    "game_rotation_junior",
    "game_rotation_senior",
    "game_detective_junior",
    "game_detective_senior",
    "game_trail_junior",
    "game_trail_senior",
    "game_pipes_junior",
    "game_pipes_senior",
    "game_shells_junior",
    "game_shells_senior",
    "game_fish_junior",
    "game_fish_senior",
    "game_sort_junior",
    "game_sort_senior",
    "game_shadows_junior",
    "game_shadows_senior",
    "menu_puzzle_page4",
    "game_blocks_junior",
    "game_blocks_win",
    "game_blocks_intro",
    "game_blocks_tall",
    "game_blocks_senior",
    "game_blocks_wide",
    "game_hanoi_mouse_win",
    "game_flash_recall",
    "game_hanoi_wide",
    "game_hanoi_hidpi",
    "board_menu",
    "board_lesson",
    "board_computer",
    "board_result",
    "board_go_ai",
    "game_pointer_flow",
    "game_respawn",
    "story_soko_delivery",
    "story_soko_win",
    "story_maze_key",
    "story_maze_switches",
    "story_maze_fog",
    "story_bomb_action",
    "story_bomb_lamps",
    "story_bomb_mouse",
    "story_bomb_team",
    "story_bomb_solo",
    "story_linkup",
    "story_pattern",
    "collection_tank_mode",
    "collection_cards",
    "collection_sudoku",
    "collection_links",
    "collection_cave",
    "collection_clouds",
    "collection_castle",
    "collection_ranger",
    "collection_bubbles",
    "collection_intro",
    "collection_mine_jump",
    "collection_rally_wide",
    "collection_knight_retry",
    "collection_rally_glide",
    "collection_mario_acorn",
    "collection_mario_carry",
    "collection_mario_combo",
    "collection_mario_fire",
];

#[derive(Resource)]
struct CaptureRunner {
    steps: Vec<Step>,
    cursor: usize,
    wait: u32,
    out: PathBuf,
    initial_age: AgeTier,
    initial_music: f32,
    keyboard: ButtonInput<KeyCode>,
    mouse: ButtonInput<MouseButton>,
    pointer: Option<Vec2>,
}

/// 解析 `--capture <scene>` / `--out <dir>`；没有 `--capture` 就返回 None（正常游戏）。
pub(super) fn requested_scene() -> Option<(String, PathBuf)> {
    let args: Vec<String> = std::env::args().collect();
    let scene = args
        .iter()
        .position(|a| a == "--capture")
        .and_then(|i| args.get(i + 1))
        .cloned()?;
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("preview_out/capture"));
    Some((scene, out))
}

pub(super) struct CapturePlugin {
    pub(super) scene: String,
    pub(super) out: PathBuf,
}

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let mut steps = Vec::new();
        if self.scene == "journey_all" || self.scene == "journey" {
            let mut tour = Script::default().goto_menu().enter(GameKind::Journey, 1);
            let end = if self.scene == "journey" {
                1
            } else {
                GameKind::Journey.max_level()
            };
            for level in 1..=end {
                tour.0.push(Step::CheckSessionLevel(level));
                tour = tour
                    .shot("west_intro")
                    .tap(InputAction::Primary)
                    .tap(InputAction::Down)
                    .tap(InputAction::Down);
                if level == 1 {
                    tour = tour.shot("west_shop");
                }
                tour = tour.tap(InputAction::Primary).tap(InputAction::Secondary);
                tour.0.push(Step::JourneyUntil(if level % 6 == 0 {
                    81
                } else {
                    49 + (level * 7) % 24
                }));
                tour = tour.shot("west_action");
                tour.0.push(Step::JourneyUntil(100));
                tour.0.push(Step::CheckResult { won: true });
                if level == 1 || level == 36 {
                    tour = tour.wait(4).shot("west_win");
                }
                if level < end {
                    tour = tour.tap(InputAction::Start).wait(3);
                }
            }
            tour = tour
                .tap(InputAction::Back)
                .wait(6)
                .shot("west_menu")
                .click(760., 43.)
                .wait(3)
                .shot("west_album");
            steps = tour.0;
        } else if self.scene == "islands_wide" {
            steps.push(Step::SetDisplay(DisplayMode::Widescreen16x9));
            for scene in ISLAND_SCENES {
                steps.extend(script_for(scene).expect("注册的场景必须有脚本").0);
            }
        } else if matches!(
            self.scene.as_str(),
            "all"
                | "boards"
                | "storybook"
                | "collection"
                | "collection_checks"
                | "islands"
                | "blocks"
        ) {
            for name in ALL_SCENES
                .iter()
                .copied()
                .chain(BOARD_SCENES.iter().map(|(name, _)| *name))
            {
                let include = match self.scene.as_str() {
                    "all" => true,
                    "blocks" => name.starts_with("game_blocks_") || name == "menu_puzzle_page4",
                    "boards" => name.starts_with("board_"),
                    "islands" => {
                        ISLAND_SCENES.contains(&name)
                            || matches!(
                                name,
                                "story_ruins"
                                    | "collection_mine_jump"
                                    | "collection_rally_glide"
                                    | "collection_knight_retry"
                                    | "menu_classic_page2"
                                    | "menu_classic_page3"
                                    | "collection_rally_wide"
                                    | "collection_ruins_win"
                                    | "collection_ninja_win"
                                    | "collection_spirits_win"
                                    | "collection_spirits_wide"
                                    | "collection_dragon_win"
                                    | "collection_dragon_pause"
                                    | "collection_knight_lost"
                            )
                    }
                    "collection" => {
                        COLLECTION_SCENES.contains(&name)
                            || ISLAND_SCENES.contains(&name)
                            || matches!(
                                name,
                                "menu_library" | "menu_classic_page2" | "menu_puzzle_page3"
                            )
                    }
                    "collection_checks" => {
                        name.starts_with("collection_")
                            || matches!(
                                name,
                                "game_hanoi_mouse_win"
                                    | "game_hanoi_wide"
                                    | "game_hanoi_hidpi"
                                    | "game_flash_recall"
                            )
                    }
                    _ => {
                        name.starts_with("board_")
                            || name.starts_with("story_")
                            || matches!(name, "game_maze" | "game_bomb_maze" | "game_sokoban")
                    }
                };
                if include {
                    steps.extend(script_for(name).expect("注册的场景必须有脚本").0);
                }
            }
        } else {
            let script = script_for(&self.scene)
                .unwrap_or_else(|| panic!("未知场景 {}，可用：{ALL_SCENES:?}", self.scene));
            steps.extend(script.0);
        }
        std::fs::create_dir_all(&self.out).expect("截图输出目录必须可创建");
        let initial_age = app.world().resource::<SaveData>().age_tier;
        let initial_music = app.world().resource::<SaveData>().settings.music_volume;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1.0 / 60.0)));
        app.insert_resource(CaptureRunner {
            steps,
            cursor: 0,
            wait: 0,
            out: self.out.clone(),
            initial_age,
            initial_music,
            keyboard: ButtonInput::default(),
            mouse: ButtonInput::default(),
            pointer: None,
        })
        .add_systems(
            PreUpdate,
            (drive_capture, remember_script_input).chain().after(InputSystems).before(ActionInputSet),
        );
    }
}

fn remember_script_input(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, mut runner: ResMut<CaptureRunner>) {
    runner.keyboard = keys.clone();
    runner.mouse = mouse.clone();
}

#[derive(SystemParam)]
struct MapVisuals<'w, 's> {
    islands: Option<ResMut<'w, super::islands::Stage>>,
    sudoku: Option<Res<'w, super::sudoku::SudokuStage>>,
    player: Query<'w, 's, (&'static Transform, &'static super::super_mario::MarioPlayer)>,
    camera: Query<'w, 's, &'static Transform, With<crate::common::pixel_canvas::InGameCamera>>,
    linkup: Option<Res<'w, super::linkup::LinkupStage>>,
    bomb: Option<Res<'w, super::bomb_maze::BMStage>>,
    bomb_players: Query<'w, 's, (&'static super::bomb_maze::BMPlayer, &'static Transform)>,
    shortcuts: Option<Res<'w, crate::common::input::ArrowShortcuts>>,
    bubbles: Option<Res<'w, super::bubble_shooter::BubbleStage>>,
    maze: Option<Res<'w, super::maze::MazeStage>>,
    gate: Query<'w, 's, (&'static Sprite, &'static Visibility), With<super::maze::MazeExit>>,
    key: Query<'w, 's, &'static Visibility, With<super::maze::MazeKey>>,
    floors: Query<
        'w,
        's,
        (&'static super::maze::MazeTile, &'static Sprite),
        With<super::maze::MazeFloor>,
    >,
    crates: Query<'w, 's, &'static Sprite, With<super::sokoban::SokoBox>>,
    art: Res<'w, super::storybook::StoryArt>,
}

// 路线来自本局生成的迷宫，按正常键位走到钥匙和出口。
fn maze_walk(stage: &super::maze::MazeStage, to_key: bool) -> Script {
    let goal = if to_key {
        stage.key.expect("本关有钥匙")
    } else {
        stage.exit
    };
    let distance = super::maze::generator::distances(
        &stage.walls,
        stage.cols as usize,
        stage.rows as usize,
        (goal.0 as usize, goal.1 as usize),
    );
    let mut at = stage.player;
    let mut script = Script::default();
    while at != goal {
        let remaining = distance[stage.index(at.0, at.1).unwrap()].expect("目标可达");
        let (x, y, action) = [
            (-1, 0, InputAction::Left),
            (1, 0, InputAction::Right),
            (0, -1, InputAction::Up),
            (0, 1, InputAction::Down),
        ]
        .into_iter()
        .map(|(dx, dy, a)| (at.0 + dx, at.1 + dy, a))
        .find(|&(x, y, _)| stage.index(x, y).and_then(|i| distance[i]) == Some(remaining - 1))
        .expect("有下一步可走");
        at = (x, y);
        script = script.tap(action);
    }
    script
}

#[allow(clippy::too_many_arguments)]
fn drive_capture(
    mut commands: Commands,
    mut runner: ResMut<CaptureRunner>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window>,
    bindings: Res<InputBindings>,
    mut canvas: ResMut<crate::common::pixel_canvas::PixelCanvasConfig>,
    mut selected: ResMut<SelectedGame>,
    mut save: ResMut<SaveData>,
    mut session: Option<ResMut<GameSession>>,
    mut next_state: ResMut<NextState<AppState>>,
    state: Res<State<AppState>>,
    board: Option<Res<super::board::BoardStage>>,
    mut visuals: MapVisuals,
    mut exit: MessageWriter<AppExit>,
) {
    // 自动化期间只使用脚本键鼠，避免桌面真实输入和窗口焦点事件污染回归结果。
    *keys = runner.keyboard.clone();
    keys.clear();
    *mouse = runner.mouse.clone();
    mouse.clear();
    if let Ok(mut window) = windows.single_mut() { window.set_cursor_position(runner.pointer); }
    if runner.wait > 0 {
        runner.wait -= 1;
        return;
    }
    let p1 = PlayerSlot::One.index();
    while runner.cursor < runner.steps.len() {
        let index = runner.cursor;
        runner.cursor += 1;
        match &runner.steps[index] {
            Step::ClickWorld(position) => {
                if let Ok(mut window) = windows.single_mut() {
                    let (w, h) = canvas.display_mode.canvas_size();
                    let scale = (window.width() / w as f32).min(window.height() / h as f32).floor().max(1.0);
                    let center = Vec2::new(window.width(), window.height()) * 0.5;
                    let point = center + *position * Vec2::new(1.0, -1.0) * (scale / crate::common::px::WORLD_PER_PX);
                    window.set_cursor_position(Some(point));
                    runner.pointer = Some(point);
                }
                mouse.press(MouseButton::Left);
            }
            Step::Click(position) => {
                if let Ok(mut window) = windows.single_mut() {
                    let scale = (window.width() / 1280.0).min(window.height() / 720.0);
                    let offset = (Vec2::new(window.width(), window.height()) - Vec2::new(1280.0, 720.0) * scale) * 0.5;
                    let point = *position * scale + offset;
                    window.set_cursor_position(Some(point));
                    runner.pointer = Some(point);
                }
                mouse.press(MouseButton::Left);
            }
            Step::RightClick => {
                mouse.press(MouseButton::Right);
            }
            Step::ReleaseMouse => {
                mouse.release(MouseButton::Left);
                mouse.release(MouseButton::Right);
            }
            Step::Key(key, pressed) => {
                if *pressed { keys.press(*key); } else { keys.release(*key); }
            }
            Step::SetAge(age) => save.age_tier = *age,
            Step::SetDisplay(mode) => { canvas.display_mode = *mode; save.settings.display_mode = *mode; }
            Step::SetDpi(scale) => {
                if let Ok(mut window) = windows.single_mut() { window.resolution.set_scale_factor_override(*scale); }
            }
            Step::CheckRespawn => {
                assert_eq!(session.as_ref().unwrap().lives, 2);
                let (tr, player) = visuals.player.single().unwrap();
                assert!(player.on_ground && player.dead_timer <= 0.0);
                let camera = visuals.camera.single().unwrap();
                let dx = tr.translation.x - camera.translation.x;
                assert!(dx.abs() < canvas.display_mode.world_width() * 0.5);
            }
            Step::ClickSudokuBlank => {
                let sudoku = visuals.sudoku.as_ref().unwrap();
                let index = sudoku.board.iter().rposition(|&n| n == 0).unwrap() as i32;
                let grid = sudoku.layout;
                let pos = grid.cell_center(index % grid.cols, index / grid.cols);
                let cursor = runner.cursor;
                runner.steps.splice(
                    cursor..cursor,
                    Script::default().click_world(pos.x, pos.y).0,
                );
            }
            Step::CheckSudokuDigit(value) => {
                let sudoku = visuals.sudoku.as_ref().unwrap();
                assert!(!sudoku.given[sudoku.cursor_index()]);
                assert_eq!(sudoku.board[sudoku.cursor_index()], *value);
            }
            Step::CheckPaused(paused) => {
                assert_eq!(session.as_ref().expect("已进入对局").paused, *paused);
            }
            Step::JourneyUntil(percent) => {
                if visuals
                    .islands
                    .as_mut()
                    .expect("已进入西游")
                    .tour_until(*percent, session.as_deref().expect("对局"))
                {
                    runner.cursor -= 1;
                    return;
                }
            }
            Step::CheckMine => {
                let game = session.as_ref().expect("已进入矿洞");
                assert_eq!(game.kind, GameKind::Mine);
                assert_eq!(game.lives, 3);
                assert!(game.score >= 230, "越过第一处缺口并收集宝石");
            }
            Step::CheckResult { won } => {
                let result = session.as_ref().expect("result needs a session");
                assert!(result.finished && result.won == *won, "实际操作未得到预期结算");
                if *won {
                    assert!(save.unlocked_levels[result.kind.index()] >= (result.level + 1).min(result.kind.max_level()));
                    let persisted = SaveData::load();
                    if result.kind.has_challenges() {
                        let mask = persisted.level_stars(result);
                        assert_eq!(mask & 1, 1);
                        if result.kind == GameKind::Dragon {
                            assert_eq!(mask, 7);
                        }
                    }
                    assert!(persisted.high_scores[result.kind.index()] >= result.score);
                    assert!(persisted.unlocked_levels[result.kind.index()] >= (result.level + 1).min(result.kind.max_level()));
                }
            }
            Step::CheckSessionLevel(level) => {
                let playing = session.as_ref().expect("level needs a session");
                assert_eq!(playing.level, *level);
                assert!(!playing.finished);
            }
            Step::CheckSelection(kind) => assert_eq!(selected.0, *kind, "菜单选择与预期不符"),
            Step::CheckCrates { total, delivered } => {
                use super::storybook::TileArt;
                assert_eq!(visuals.crates.iter().count(), *total);
                assert_eq!(
                    visuals
                        .crates
                        .iter()
                        .filter(|s| s.rect == Some(TileArt::Delivered.rect()))
                        .count(),
                    *delivered
                );
                assert_eq!(
                    visuals
                        .crates
                        .iter()
                        .filter(|s| s.rect == Some(TileArt::Parcel.rect()))
                        .count(),
                    total - delivered
                );
            }
            Step::WalkMaze { to_key } => {
                let path = maze_walk(visuals.maze.as_deref().expect("迷宫已进入"), *to_key);
                let cursor = runner.cursor;
                runner.steps.splice(cursor..cursor, path.0);
            }
            Step::LinkPair => {
                let stage = visuals.linkup.as_deref().expect("已进入连连看");
                assert!(stage.shuffles >= 1);
                let (a, b) =
                    super::linkup::link::find_any_move(&stage.tiles, stage.cols, stage.rows)
                        .expect("可配对");
                let mut clicks = Script::default();
                for (x, y) in [a, b] {
                    let pos = stage.layout.cell_center(x, y);
                    clicks = clicks.click_world(pos.x, pos.y);
                }
                let cursor = runner.cursor;
                runner.steps.splice(cursor..cursor, clicks.0);
            }
            Step::CheckLinkPairs(left) => assert_eq!(
                visuals.linkup.as_deref().expect("已进入连连看").pairs_left,
                *left
            ),
            Step::CheckBombFire => {
                let (player, _) = visuals.bomb_players.single().expect("单人模式只生成一人");
                assert_eq!(player.bomb_range, 2, "炸开砖后应该能拿到火力");
            }
            Step::CheckBombWalk => {
                let (_, tf) = visuals.bomb_players.single().expect("单人模式只生成一人");
                assert!(
                    tf.translation.truncate().distance(Vec2::new(-228., 62.)) < 3.,
                    "鼠标单击转弯 {:?}",
                    tf.translation
                );
            }
            Step::SwapBubbles => {
                let stage = visuals.bubbles.as_deref().expect("已进入泡泡龙");
                assert_ne!(stage.current, stage.next);
                let mut clicks = Script::default().click_world(236., -166.);
                clicks.0.push(Step::CheckSwapped(stage.next, stage.current));
                let cursor = runner.cursor;
                runner.steps.splice(cursor..cursor, clicks.0);
            }
            Step::CheckSwapped(a, b) => {
                let stage = visuals.bubbles.as_deref().expect("已进入泡泡龙");
                assert_eq!((stage.current, stage.next), (*a, *b));
                assert!(!stage.shot_active);
            }
            Step::CheckBomb { lit, joined } => {
                let stage = visuals.bomb.as_deref().expect("已进入炸弹迷宫");
                assert_eq!((stage.lit, stage.two_player), (*lit, *joined));
                assert_eq!(stage.p1_lives, 3);
                assert_eq!(visuals.shortcuts.is_some(), !joined);
                assert_eq!(
                    visuals.bomb_players.iter().count(),
                    1 + usize::from(*joined)
                );
            }
            Step::CheckMaze { has_key } => {
                use super::storybook::TileArt;
                let maze = visuals.maze.as_deref().expect("迷宫已进入");
                let (gate, vis) = visuals.gate.single().expect("迷宫出口");
                assert_eq!(maze.has_key, *has_key);
                assert_eq!(
                    gate.rect,
                    Some(
                        if maze.exit_open() {
                            TileArt::OpenGate
                        } else {
                            TileArt::ClosedGate
                        }
                        .rect()
                    )
                );
                assert_eq!(
                    *vis == Visibility::Hidden,
                    !maze.is_visible(maze.exit.0, maze.exit.1)
                );
                let (x, y) = maze.key.expect("迷宫钥匙");
                assert_eq!(
                    *visuals.key.single().unwrap() == Visibility::Hidden,
                    *has_key || !maze.is_visible(x, y)
                );
                for (tile, sprite) in &visuals.floors {
                    let walked = maze.visited[maze.index(tile.col, tile.row).unwrap()];
                    assert_eq!(
                        sprite.image,
                        if walked {
                            visuals.art.walked.clone()
                        } else {
                            visuals.art.floor.clone()
                        }
                    );
                }
            }
            Step::CheckGo(size, captures, reviewing) => assert_eq!(
                board
                    .as_deref()
                    .and_then(super::board::BoardStage::go_progress),
                Some((*size, *captures, *reviewing)),
                "围棋盘型、提子或数子状态不符"
            ),
            Step::CheckBoard(ply, lesson) => assert_eq!(
                board.as_deref().expect("棋盘应该已打开").progress(),
                (*ply, *lesson)
            ),
            Step::CheckBoardMode(mode, level) => {
                assert_eq!((save.board_mode, save.difficulty), (*mode, *level))
            }
            Step::CheckLevel(level) => assert_eq!(save.selected_levels[selected.0.index()], *level, "鼠标选关未生效"),
            Step::CheckAge { toggled } => assert_eq!(save.age_tier, if *toggled { runner.initial_age.toggled() } else { runner.initial_age }, "年龄档切换未生效"),
            Step::CheckState(expected) => assert_eq!(state.get(), expected, "菜单/游戏状态与预期不符"),
            Step::CheckMusicIncrease => assert!((save.settings.music_volume - (runner.initial_music + 0.1).min(1.0)).abs() < 0.001, "鼠标音量加号未生效"),
            Step::Press(action) => {
                keys.press(bindings.0[p1].binding(*action).keyboard.key_code());
            }
            Step::Release(action) => {
                keys.release(bindings.0[p1].binding(*action).keyboard.key_code());
            }
            Step::Wait(frames) => {
                runner.wait = *frames;
                return;
            }
            Step::EnterGame(kind, level) => {
                let idx = kind.index();
                let level = (*level).clamp(1, kind.max_level());
                save.unlocked_levels[idx] = save.unlocked_levels[idx].max(level);
                save.selected_levels[idx] = level;
                selected.0 = *kind;
                next_state.set(AppState::Playing);
                return;
            }
            Step::ForceResult { won } => {
                if let Some(session) = session.as_mut() {
                    session.finished = true;
                    session.won = *won;
                }
                return;
            }
            Step::ToMenu => {
                next_state.set(AppState::Menu);
                return;
            }
            Step::Shot(name) => {
                let name = match (*name, session.as_deref()) {
                    ("west_intro" | "west_action" | "west_win", Some(g)) => {
                        format!("{name}_{:02}", g.level)
                    }
                    _ => name.to_string(),
                };
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(runner.out.join(format!("{name}_win.png"))));
                runner.wait = SHOT_SETTLE;
                return;
            }
        }
    }
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_scene_has_a_script() {
        for name in ALL_SCENES {
            assert!(script_for(name).is_some(), "场景 {name} 没有脚本");
        }
    }

    #[test]
    fn every_scene_takes_exactly_one_shot() {
        for name in ALL_SCENES {
            let script = script_for(name).unwrap();
            let shots = script
                .0
                .iter()
                .filter(|s| matches!(s, Step::Shot(_)))
                .count();
            assert_eq!(shots, 1, "场景 {name} 的截图数应为 1");
        }
    }
}
