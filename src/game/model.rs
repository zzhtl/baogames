use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::common::constants::SAVE_FILE;
use crate::common::settings::UserSettings;

const SAVE_MAGIC: [u8; 4] = *b"BAOG";
const SAVE_VERSION: u16 = 12;

/// 经典占 0..8、38..50 和 51，益智占 8..26、32..38 和 50，棋类保持在 26..32。
///
/// 新增游戏在末尾追加。替换游戏保留编号，旧存档迁移时重置对应进度。
pub(super) const SAVE_SLOTS: usize = GameKind::ALL.len();

/// 1.x 裸结构 `[u32;8] + [u8;8] + f32` 的精确长度。
///
/// bincode 的自由函数允许尾部多余字节，不卡死长度的话，任何 ≥44 字节的缓冲
/// （包括 216 字节的 v2 信封）都会被解成一份垃圾数据。
const LEGACY_SAVE_LEN: usize = 44;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub(super) enum AppState {
    #[default]
    Menu,
    Playing,
}

/// 卡带墙的分栏，经典包含动作、射击、跑酷和竞速等玩法。
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
pub(super) enum GameCategory {
    #[default]
    Classic,
    Puzzle,
    Board,
}

impl GameCategory {
    pub(super) const ALL: [GameCategory; 3] = [Self::Classic, Self::Puzzle, Self::Board];

    pub(super) const fn label(self) -> &'static str {
        match self {
            GameCategory::Classic => "经典",
            GameCategory::Puzzle => "益智",
            GameCategory::Board => "棋类",
        }
    }

    pub(super) const fn games(self) -> &'static [GameKind] {
        match self {
            GameCategory::Classic => GameKind::CLASSIC,
            GameCategory::Puzzle => GameKind::PUZZLE,
            GameCategory::Board => GameKind::BOARD,
        }
    }

    pub(super) fn adjacent(self, delta: i8) -> Self {
        Self::ALL[(self as i8 + delta).rem_euclid(Self::ALL.len() as i8) as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum BoardMode {
    #[default]
    Learn,
    Computer,
    Local,
}

impl BoardMode {
    pub(super) const ALL: [Self; 3] = [Self::Learn, Self::Computer, Self::Local];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Learn => "跟我学",
            Self::Computer => "人机对弈",
            Self::Local => "同屏双人",
        }
    }

    pub(super) fn adjacent(self, delta: i8) -> Self {
        Self::ALL[(self as i8 + delta).rem_euclid(Self::ALL.len() as i8) as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum GoSize {
    #[default]
    Nineteen,
    Nine,
}

impl GoSize {
    pub(super) fn lines(self) -> i8 {
        match self {
            Self::Nineteen => 19,
            Self::Nine => 9,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Nineteen => "十九路",
            Self::Nine => "九路",
        }
    }

    pub(super) fn other(self) -> Self {
        match self {
            Self::Nineteen => Self::Nine,
            Self::Nine => Self::Nineteen,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Difficulty {
    #[default]
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Difficulty {
    pub(super) const ALL: [Self; 4] = [Self::Easy, Self::Medium, Self::Hard, Self::Expert];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Easy => "简单",
            Self::Medium => "中等",
            Self::Hard => "困难",
            Self::Expert => "专家",
        }
    }

    pub(super) fn adjacent(self, delta: i8) -> Self {
        Self::ALL[(self as i8 + delta).rem_euclid(Self::ALL.len() as i8) as usize]
    }
}

/// 益智游戏的年龄档。进游戏前在选关面板里切，决定起始网格、限时和干扰强度。
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub(super) enum AgeTier {
    /// 5-7 岁：网格更小、限时更宽、不开高阶干扰规则。
    #[default]
    Junior,
    /// 8-12 岁：走完整难度曲线。
    Senior,
}

impl AgeTier {
    pub(super) const fn label(self) -> &'static str {
        match self {
            AgeTier::Junior => "5-7 岁",
            AgeTier::Senior => "8-12 岁",
        }
    }

    pub(super) const fn toggled(self) -> Self {
        match self {
            AgeTier::Junior => AgeTier::Senior,
            AgeTier::Senior => AgeTier::Junior,
        }
    }

    /// 低龄档把限时放宽的倍率。
    pub(super) const fn time_scale(self) -> f32 {
        match self {
            AgeTier::Junior => 1.5,
            AgeTier::Senior => 1.0,
        }
    }

    pub(super) const fn is_junior(self) -> bool {
        matches!(self, AgeTier::Junior)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub(super) enum GameKind {
    Tank,
    BombMaze,
    Escort,
    SuperMario,
    Contra,
    BubbleBobble,
    MemoryMatch,
    Sokoban,
    Schulte,
    Stroop,
    Sudoku,
    Sliding,
    MazeRun,
    LinkUp,
    Simon,
    SpotDiff,
    Pattern,
    FlashGrid,
    Mirror,
    GoNoGo,
    Balance,
    Hanoi,
    LightsOut,
    Coding,
    Rotation,
    Detective,
    Xiangqi,
    Go,
    Junqi,
    Chess,
    ChineseCheckers,
    Reversi,
    StarTrail,
    Pipes,
    Shells,
    FishFocus,
    FruitSort,
    Shadows,
    Mine,
    Rally,
    Ruins,
    Spirits,
    Paint,
    Dive,
    Glide,
    Brawl,
    Ninja,
    Knight,
    Mage,
    Dragon,
    Blocks,
    Journey,
}

impl GameKind {
    /// 经典栏的前 8 款对应存档的前 8 个下标，后续游戏从末尾追加。
    pub(super) const CLASSIC: &'static [GameKind] = &[
        GameKind::Tank,
        GameKind::BombMaze,
        GameKind::Escort,
        GameKind::SuperMario,
        GameKind::Contra,
        GameKind::BubbleBobble,
        GameKind::MemoryMatch,
        GameKind::Sokoban,
        GameKind::Mine,
        GameKind::Rally,
        GameKind::Ruins,
        GameKind::Spirits,
        GameKind::Paint,
        GameKind::Dive,
        GameKind::Glide,
        GameKind::Brawl,
        GameKind::Ninja,
        GameKind::Knight,
        GameKind::Mage,
        GameKind::Dragon,
        GameKind::Journey,
    ];

    /// 益智栏按大厅显示顺序排列，新增游戏的存档槽位在棋类之后。
    pub(super) const PUZZLE: &'static [GameKind] = &[
        GameKind::Schulte,
        GameKind::Stroop,
        GameKind::Sudoku,
        GameKind::Sliding,
        GameKind::MazeRun,
        GameKind::LinkUp,
        GameKind::Simon,
        GameKind::SpotDiff,
        GameKind::Pattern,
        GameKind::FlashGrid,
        GameKind::Mirror,
        GameKind::GoNoGo,
        GameKind::Balance,
        GameKind::Hanoi,
        GameKind::LightsOut,
        GameKind::Coding,
        GameKind::Rotation,
        GameKind::Detective,
        GameKind::StarTrail,
        GameKind::Pipes,
        GameKind::Shells,
        GameKind::FishFocus,
        GameKind::FruitSort,
        GameKind::Shadows,
        GameKind::Blocks,
    ];

    pub(super) const BOARD: &'static [GameKind] = &[
        GameKind::Xiangqi,
        GameKind::Go,
        GameKind::Junqi,
        GameKind::Chess,
        GameKind::ChineseCheckers,
        GameKind::Reversi,
    ];

    /// 全部游戏按存档槽位顺序排列。
    pub(super) const ALL: &'static [GameKind] = &[
        GameKind::Tank,
        GameKind::BombMaze,
        GameKind::Escort,
        GameKind::SuperMario,
        GameKind::Contra,
        GameKind::BubbleBobble,
        GameKind::MemoryMatch,
        GameKind::Sokoban,
        GameKind::Schulte,
        GameKind::Stroop,
        GameKind::Sudoku,
        GameKind::Sliding,
        GameKind::MazeRun,
        GameKind::LinkUp,
        GameKind::Simon,
        GameKind::SpotDiff,
        GameKind::Pattern,
        GameKind::FlashGrid,
        GameKind::Mirror,
        GameKind::GoNoGo,
        GameKind::Balance,
        GameKind::Hanoi,
        GameKind::LightsOut,
        GameKind::Coding,
        GameKind::Rotation,
        GameKind::Detective,
        GameKind::Xiangqi,
        GameKind::Go,
        GameKind::Junqi,
        GameKind::Chess,
        GameKind::ChineseCheckers,
        GameKind::Reversi,
        GameKind::StarTrail,
        GameKind::Pipes,
        GameKind::Shells,
        GameKind::FishFocus,
        GameKind::FruitSort,
        GameKind::Shadows,
        GameKind::Mine,
        GameKind::Rally,
        GameKind::Ruins,
        GameKind::Spirits,
        GameKind::Paint,
        GameKind::Dive,
        GameKind::Glide,
        GameKind::Brawl,
        GameKind::Ninja,
        GameKind::Knight,
        GameKind::Mage,
        GameKind::Dragon,
        GameKind::Blocks,
        GameKind::Journey,
    ];

    pub(super) const TRAINING: &[GameKind] = &[
        GameKind::Pattern,
        GameKind::FlashGrid,
        GameKind::Mirror,
        GameKind::GoNoGo,
        GameKind::Balance,
        GameKind::Hanoi,
        GameKind::LightsOut,
        GameKind::Coding,
        GameKind::Rotation,
        GameKind::Detective,
        GameKind::StarTrail,
        GameKind::Pipes,
        GameKind::Shells,
        GameKind::FishFocus,
        GameKind::FruitSort,
        GameKind::Shadows,
        GameKind::Blocks,
    ];

    pub(super) fn index(self) -> usize {
        match self {
            GameKind::Tank => 0,
            GameKind::BombMaze => 1,
            GameKind::Escort => 2,
            GameKind::SuperMario => 3,
            GameKind::Contra => 4,
            GameKind::BubbleBobble => 5,
            GameKind::MemoryMatch => 6,
            GameKind::Sokoban => 7,
            GameKind::Schulte => 8,
            GameKind::Stroop => 9,
            GameKind::Sudoku => 10,
            GameKind::Sliding => 11,
            GameKind::MazeRun => 12,
            GameKind::LinkUp => 13,
            GameKind::Simon => 14,
            GameKind::SpotDiff => 15,
            GameKind::Pattern => 16,
            GameKind::FlashGrid => 17,
            GameKind::Mirror => 18,
            GameKind::GoNoGo => 19,
            GameKind::Balance => 20,
            GameKind::Hanoi => 21,
            GameKind::LightsOut => 22,
            GameKind::Coding => 23,
            GameKind::Rotation => 24,
            GameKind::Detective => 25,
            GameKind::Xiangqi => 26,
            GameKind::Go => 27,
            GameKind::Junqi => 28,
            GameKind::Chess => 29,
            GameKind::ChineseCheckers => 30,
            GameKind::Reversi => 31,
            GameKind::StarTrail => 32,
            GameKind::Pipes => 33,
            GameKind::Shells => 34,
            GameKind::FishFocus => 35,
            GameKind::FruitSort => 36,
            GameKind::Shadows => 37,
            GameKind::Mine => 38,
            GameKind::Rally => 39,
            GameKind::Ruins => 40,
            GameKind::Spirits => 41,
            GameKind::Paint => 42,
            GameKind::Dive => 43,
            GameKind::Glide => 44,
            GameKind::Brawl => 45,
            GameKind::Ninja => 46,
            GameKind::Knight => 47,
            GameKind::Mage => 48,
            GameKind::Dragon => 49,
            GameKind::Blocks => 50,
            GameKind::Journey => 51,
        }
    }

    pub(super) fn category(self) -> GameCategory {
        if Self::BOARD.contains(&self) {
            GameCategory::Board
        } else if GameCategory::Puzzle.games().contains(&self) {
            GameCategory::Puzzle
        } else {
            GameCategory::Classic
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            GameKind::Tank => "1 坦克大战",
            GameKind::BombMaze => "2 炸弹迷宫",
            GameKind::Escort => "3 云港护航",
            GameKind::SuperMario => "4 超级玛丽",
            GameKind::Contra => "5 魂斗罗",
            GameKind::BubbleBobble => "6 泡泡龙",
            GameKind::MemoryMatch => "7 记忆翻翻乐",
            GameKind::Sokoban => "8 推箱子",
            GameKind::Schulte => "9 舒尔特方格",
            GameKind::Stroop => "10 色字大挑战",
            GameKind::Sudoku => "11 儿童数独",
            GameKind::Sliding => "12 数字华容道",
            GameKind::MazeRun => "13 迷宫探险",
            GameKind::LinkUp => "14 连连看",
            GameKind::Simon => "15 记忆序列",
            GameKind::SpotDiff => "16 找不同",
            GameKind::Pattern => "17 规律接龙",
            GameKind::FlashGrid => "18 闪记方格",
            GameKind::Mirror => "19 镜像画室",
            GameKind::GoNoGo => "20 红绿灯反应",
            GameKind::Balance => "21 天平配数",
            GameKind::Hanoi => "22 汉诺塔",
            GameKind::LightsOut => "23 熄灯挑战",
            GameKind::Coding => "24 路线编程",
            GameKind::Rotation => "25 旋转拼图",
            GameKind::Detective => "26 目标侦探",
            GameKind::Xiangqi => "27 中国象棋",
            GameKind::Go => "28 围棋",
            GameKind::Junqi => "29 军棋",
            GameKind::Chess => "30 国际象棋",
            GameKind::ChineseCheckers => "31 跳棋",
            GameKind::Reversi => "32 黑白棋",
            GameKind::StarTrail => "33 小龟摘星",
            GameKind::Pipes => "34 水管浇花",
            GameKind::Shells => "35 贝壳寻宝",
            GameKind::FishFocus => "36 金圈小鱼",
            GameKind::FruitSort => "37 森林分篮",
            GameKind::Shadows => "38 影子拼拼",
            GameKind::Mine => "39 矿洞大逃亡",
            GameKind::Rally => "40 飞翼拉力赛",
            GameKind::Ruins => "41 风铃遗迹",
            GameKind::Spirits => "42 星灵对决",
            GameKind::Paint => "43 彩墨派对",
            GameKind::Brawl => "46 浮岛拳王",
            GameKind::Dive => "44 深海探宝",
            GameKind::Glide => "45 云海滑翔",
            GameKind::Ninja => "47 月影忍者",
            GameKind::Knight => "48 银盾骑士",
            GameKind::Mage => "49 星塔法师",
            GameKind::Dragon => "50 驯龙山谷",
            GameKind::Blocks => "51 堆积木",
            GameKind::Journey => "52 西游记世界",
        }
    }

    pub(super) fn goal_text(self) -> &'static str {
        match self {
            GameKind::Tank => "保护基地，击败所有小坦克",
            GameKind::BombMaze => "炸砖开路，点亮灯台，打开拱门",
            GameKind::Escort => "拦截蜂群，反弹蜂后的弹幕，守住飞艇",
            GameKind::SuperMario => "丢橡果，扔龟壳，吃花连发火球！",
            GameKind::Contra => "8 方向射击，吃道具，击破要塞 BOSS",
            GameKind::BubbleBobble => "瞄准三连同色，清空所有泡泡！",
            GameKind::MemoryMatch => "记住图案的位置，把所有卡片配成对！",
            GameKind::Sokoban => "把所有箱子推到目标点，从易到难十连关！",
            GameKind::Schulte => "按数字顺序点满整张方格，越快越好！",
            GameKind::Stroop => "看颜色还是看字义？别被字骗了！",
            GameKind::Sudoku => "每行每列每宫，数字都不能重复！",
            GameKind::Sliding => "滑动数字块，把它们排回顺序！",
            GameKind::MazeRun => "选对岔路，找钥匙，踩开关，走到拱门！",
            GameKind::LinkUp => "连起一样的图案，拐弯别超过两次！",
            GameKind::Simon => "看清灯光顺序，照着按回去！",
            GameKind::SpotDiff => "两张图哪里不一样？全找出来！",
            GameKind::Pattern => "观察前面的规律，选出下一项",
            GameKind::FlashGrid => "记住亮起的格子，再把它们找回来",
            GameKind::Mirror => "沿中间的镜子，画出对称图案",
            GameKind::GoNoGo => "认准目标再按键，其他图案耐心等待",
            GameKind::Balance => "选出合适的砝码，让天平两边相等",
            GameKind::Hanoi => "每次移动一个圆盘，大盘不能压小盘",
            GameKind::LightsOut => "点击翻转十字灯，把灯全部熄灭",
            GameKind::Coding => "先排好方向指令，再带机器人到终点",
            GameKind::Rotation => "旋转右边图形，让它和左边完全一致",
            GameKind::Detective => "认准颜色和形状，找齐目标图案",
            GameKind::Xiangqi => "守好九宫，用车马炮将住对方的将",
            GameKind::Go => "十九路围棋，黑先白后，落子围地，也可选九路练习",
            GameKind::Junqi => "看清明棋的军衔，穿过行营夺取军旗",
            GameKind::Chess => "保护国王，调动棋子将死对手",
            GameKind::ChineseCheckers => "沿六角星棋盘搭桥，把十颗弹珠送回对面的家",
            GameKind::Reversi => "用自己的棋子夹住对手，把棋盘翻成你的颜色",
            GameKind::StarTrail => "带小龟摘齐星星，每格只走一次",
            GameKind::Pipes => "转动水管，让水流过每一段，浇到花朵",
            GameKind::Shells => "盯住藏星星的贝壳，看它换到了哪里",
            GameKind::FishFocus => "别被鱼群带跑，找出金圈小鱼的方向",
            GameKind::FruitSort => "把相同的宝贝装满一篮，试试借用空篮",
            GameKind::Shadows => "看看叠在一起的影子，找出藏着的图案",
            GameKind::Mine => "空中开钻破悬石，集宝石换护罩",
            GameKind::Rally => "跟车蓄力超车，展翼翻滚加速冲线",
            GameKind::Ruins => "敲响古铃，冲破紫盾，带回山谷的风",
            GameKind::Spirits => "集齐三色星印，合击唤醒月湖守护者",
            GameKind::Paint => "占领光圈扩散彩墨，青色面积领先就赢",
            GameKind::Brawl => "连拳蓄力，跳起反击，把雪狼打出擂台",
            GameKind::Dive => "借潮流下潜，声波解锁，带宝箱返航",
            GameKind::Glide => "冲刺穿过红色电环，连穿得分再降落",
            GameKind::Ninja => "赶在警钟前取回密令，躲过守卫",
            GameKind::Knight => "蓝光架盾，红光后撤，趁破绽攻破城门",
            GameKind::Mage => "布雷阵、冰封三路，用火球守住星塔",
            GameKind::Dragon => "驯龙破笼，躲开追兵，护送龙蛋归巢",
            GameKind::Blocks => "照着模型搭积木，再挑战从三个方向看图搭建",
            GameKind::Journey => "挥棒闯六境，逛仙市，寻宝破阵过三十六关",
        }
    }

    pub(super) const fn is_adventure(self) -> bool {
        matches!(
            self,
            Self::Escort
                | Self::Mine
                | Self::Ruins
                | Self::Spirits
                | Self::Paint
                | Self::Dive
                | Self::Glide
                | Self::Brawl
                | Self::Ninja
                | Self::Knight
                | Self::Mage
                | Self::Dragon
                | Self::Journey
        )
    }

    pub(super) const fn has_challenges(self) -> bool {
        self.is_adventure() || matches!(self, Self::Rally)
    }

    pub(super) const fn max_level(self) -> u8 {
        match self {
            GameKind::SuperMario => 4,
            GameKind::Journey => 36,
            GameKind::Mine | GameKind::Rally => 20,
            Self::Xiangqi
            | Self::Go
            | Self::Junqi
            | Self::Chess
            | Self::ChineseCheckers
            | Self::Reversi => 1,
            _ => 10,
        }
    }

    /// 卡带墙上的短名（去掉 `title()` 前面的编号）。
    pub(super) fn short_title(self) -> &'static str {
        let t = self.title();
        t.split_once(' ').map(|(_, name)| name).unwrap_or(t)
    }
}

#[derive(Resource)]
pub(super) struct SelectedGame(pub(super) GameKind);

/// 三个目标从左到右固定对应通关、技巧、进阶。只有通关时才合并到存档。
#[derive(Clone, Copy)]
pub(super) struct Goals {
    pub names: [&'static str; 3],
    pub mask: u8,
}

impl Goals {
    pub fn new(won: bool, skill: (&'static str, bool), mastery: (&'static str, bool)) -> Self {
        Self {
            names: ["通关", skill.0, mastery.0],
            mask: u8::from(won) | (u8::from(skill.1) << 1) | (u8::from(mastery.1) << 2),
        }
    }
}

/// 短按最多保留五个固定步，能执行时只消费一次。
#[derive(Default)]
pub(super) struct TapBuffer(u8);

impl TapBuffer {
    pub fn take(&mut self, pressed: bool, ready: bool) -> bool {
        if pressed {
            self.0 = 5;
        }
        if self.0 == 0 {
            return false;
        }
        self.0 = if ready { 0 } else { self.0 - 1 };
        ready
    }
}

#[derive(Resource, Clone, Serialize, Deserialize)]
pub(super) struct SaveData {
    #[serde(with = "slots")]
    pub(super) high_scores: [u32; SAVE_SLOTS],
    #[serde(with = "slots")]
    pub(super) unlocked_levels: [u8; SAVE_SLOTS],
    #[serde(with = "slots")]
    pub(super) selected_levels: [u8; SAVE_SLOTS],
    pub(super) settings: UserSettings,
    pub(super) age_tier: AgeTier,
    pub(super) board_mode: BoardMode,
    pub(super) difficulty: Difficulty,
    #[serde(with = "slots")]
    pub(super) stars: [Vec<u8>; SAVE_SLOTS],
    pub(super) album: super::surprise::Album,
}

// v10 和 v11 在原字段后追加每款游戏 20 个固定星级槽。
#[derive(Deserialize)]
struct SaveDataV11<const N: usize> {
    base: SaveDataV9<N>,
    #[serde(with = "slots")]
    stars: [[u8; 20]; N],
}

/// v6 到 v9 只有槽位数不同，旧档没有逐关挑战。
#[derive(Serialize, Deserialize)]
struct SaveDataV9<const N: usize> {
    #[serde(with = "slots")]
    pub(super) high_scores: [u32; N],
    #[serde(with = "slots")]
    pub(super) unlocked_levels: [u8; N],
    #[serde(with = "slots")]
    pub(super) selected_levels: [u8; N],
    pub(super) settings: UserSettings,
    pub(super) age_tier: AgeTier,
    pub(super) board_mode: BoardMode,
    pub(super) difficulty: Difficulty,
}

// serde 的数组实现只到 32 项。v6 起按序列保存，读回时仍要求对应版本的槽位数完全匹配。
mod slots {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    pub fn serialize<T: Serialize, S: Serializer>(values: &[T], s: S) -> Result<S::Ok, S::Error> {
        values.serialize(s)
    }

    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>, const N: usize>(
        d: D,
    ) -> Result<[T; N], D::Error> {
        Vec::<T>::deserialize(d)?
            .try_into()
            .map_err(|_| D::Error::custom("存档槽位数量不符"))
    }
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            high_scores: [0; SAVE_SLOTS],
            unlocked_levels: [1; SAVE_SLOTS],
            selected_levels: [1; SAVE_SLOTS],
            settings: UserSettings::default(),
            age_tier: AgeTier::default(),
            board_mode: BoardMode::default(),
            difficulty: Difficulty::default(),
            stars: std::array::from_fn(|i| vec![0; GameKind::ALL[i].max_level() as usize]),
            album: default(),
        }
    }
}

/// 1.x 版本直接序列化的存档形状，字段顺序不可修改。
#[derive(Serialize, Deserialize)]
struct LegacySaveData {
    high_scores: [u32; 8],
    unlocked_levels: [u8; 8],
    volume: f32,
}

/// v2（8 槽）存档的冻结快照，字段顺序与类型不可修改。
#[derive(Serialize, Deserialize)]
struct SaveDataV2 {
    high_scores: [u32; 8],
    unlocked_levels: [u8; 8],
    selected_levels: [u8; 8],
    settings: UserSettings,
}

#[derive(Serialize, Deserialize)]
struct SaveEnvelopeV2 {
    magic: [u8; 4],
    version: u16,
    data: SaveDataV2,
}

/// v3（16 槽）冻结快照；扩容时完整保留既有游戏与年龄档。
#[derive(Serialize, Deserialize)]
struct SaveDataV3 {
    high_scores: [u32; 16],
    unlocked_levels: [u8; 16],
    selected_levels: [u8; 16],
    settings: UserSettings,
    age_tier: AgeTier,
}

#[derive(Serialize, Deserialize)]
struct SaveEnvelopeV3 {
    magic: [u8; 4],
    version: u16,
    data: SaveDataV3,
}

/// v4 的 26 个槽位和字段顺序与已发布存档一致。
#[derive(Serialize, Deserialize)]
struct SaveDataV4 {
    high_scores: [u32; 26],
    unlocked_levels: [u8; 26],
    selected_levels: [u8; 26],
    settings: UserSettings,
    age_tier: AgeTier,
}

/// v5 的最后六个槽位是棋类，不能随大厅分类重新排序。
#[derive(Deserialize)]
struct SaveDataV5 {
    high_scores: [u32; 32],
    unlocked_levels: [u8; 32],
    selected_levels: [u8; 32],
    settings: UserSettings,
    age_tier: AgeTier,
    board_mode: BoardMode,
    difficulty: Difficulty,
}

#[derive(Serialize, Deserialize)]
struct SaveEnvelope<T = SaveData> {
    magic: [u8; 4],
    version: u16,
    data: T,
}

/// 只含定长头的视图。
///
/// bincode 允许尾部多余字节，所以任何 ≥6 字节的缓冲都能解出它 —— 这正是分流
/// 的关键：整条信封一旦因 `data` 段长度对不上而 `Err`，就再也读不到 `version`。
#[derive(Deserialize)]
struct SaveHeader {
    magic: [u8; 4],
    version: u16,
}

/// 存档文件的绝对路径。
///
/// macOS 下放到 `~/Library/Application Support/BaoGames/`：从 Finder 启动 `.app` 时
/// 工作目录是 `/`，用相对路径写入会静默失败、存档丢失。其它平台保持运行目录下的
/// 相对路径，开发期 `cargo run` 行为不变。
fn save_path() -> std::path::PathBuf {
    // 无头截图跑起来会读写存档，而 baogames.save 是入库文件——必须能重定向，
    // 否则每截一轮图工作区就脏一次。
    #[cfg(feature = "devtools")]
    if let Some(path) = std::env::var_os("BAOGAMES_SAVE_PATH") {
        return std::path::PathBuf::from(path);
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let dir = std::path::Path::new(&home).join("Library/Application Support/BaoGames");
        let _ = fs::create_dir_all(&dir);
        return dir.join(SAVE_FILE);
    }
    std::path::PathBuf::from(SAVE_FILE)
}

impl SaveData {
    pub(super) fn load() -> Self {
        let Ok(bytes) = fs::read(save_path()) else {
            return Self::default();
        };
        Self::decode(&bytes).unwrap_or_default()
    }

    /// 解码顺序：先读 6 字节头按 version 分流；**带 magic 的一律不回落到 1.x 分支**。
    ///
    /// 回落是会真出事的：v2 信封 216 字节，拿去解 44 字节的 `LegacySaveData` 会因
    /// 允许尾部字节而**成功**，解出的 `volume` 落在 v2 的 `unlocked_levels` 上，
    /// clamp 后约等于 0 —— 玩家的音乐音效会莫名其妙全部静音。
    fn decode(bytes: &[u8]) -> Option<Self> {
        if let Ok(header) = bincode::deserialize::<SaveHeader>(bytes)
            && header.magic == SAVE_MAGIC
        {
            let mut data = match header.version {
                SAVE_VERSION => bincode::deserialize::<SaveEnvelope>(bytes).ok()?.data,
                11 => Self::expand_stars::<51>(bytes)?,
                10 => Self::expand_stars::<50>(bytes)?,
                9 => Self::expand_slots::<50>(bytes)?,
                8 => Self::expand_slots::<43>(bytes)?,
                7 => Self::expand_slots::<40>(bytes)?,
                6 => Self::expand_slots::<38>(bytes)?,
                5 => {
                    let old = bincode::deserialize::<SaveEnvelope<SaveDataV5>>(bytes)
                        .ok()?
                        .data;
                    let mut data = Self {
                        settings: old.settings,
                        age_tier: old.age_tier,
                        board_mode: old.board_mode,
                        difficulty: old.difficulty,
                        ..Self::default()
                    };
                    data.high_scores[..32].copy_from_slice(&old.high_scores);
                    data.unlocked_levels[..32].copy_from_slice(&old.unlocked_levels);
                    data.selected_levels[..32].copy_from_slice(&old.selected_levels);
                    data
                }
                4 => {
                    let old = bincode::deserialize::<SaveEnvelope<SaveDataV4>>(bytes)
                        .ok()?
                        .data;
                    let mut data = Self {
                        settings: old.settings,
                        age_tier: old.age_tier,
                        ..Self::default()
                    };
                    data.high_scores[..26].copy_from_slice(&old.high_scores);
                    data.unlocked_levels[..26].copy_from_slice(&old.unlocked_levels);
                    data.selected_levels[..26].copy_from_slice(&old.selected_levels);
                    data
                }
                3 => Self::migrate_v3(bincode::deserialize::<SaveEnvelopeV3>(bytes).ok()?.data),
                2 => Self::migrate_v2(bincode::deserialize::<SaveEnvelopeV2>(bytes).ok()?.data),
                // 未知版本（含从更新的构建降级回来）明确拒绝，宁可回默认档也不猜。
                _ => return None,
            };
            if header.version <= 8 {
                data.clear_replaced_games();
            }
            data.sanitize();
            return Some(data);
        }
        if bytes.len() == LEGACY_SAVE_LEN
            && let Ok(legacy) = bincode::deserialize::<LegacySaveData>(bytes)
        {
            let mut data = Self::migrate_legacy(legacy);
            data.clear_replaced_games();
            data.sanitize();
            return Some(data);
        }
        None
    }

    // v9 保留旧编号，但三个新玩法的计分和关卡与原版不通用。
    fn clear_replaced_games(&mut self) {
        for kind in [GameKind::Escort, GameKind::Mine, GameKind::Rally] {
            let i = kind.index();
            self.high_scores[i] = 0;
            self.unlocked_levels[i] = 1;
            self.selected_levels[i] = 1;
        }
    }

    fn expand_stars<const N: usize>(bytes: &[u8]) -> Option<Self> {
        let old = bincode::deserialize::<SaveEnvelope<SaveDataV11<N>>>(bytes)
            .ok()?
            .data;
        let mut data = Self::migrate_slots(old.base);
        for (dest, src) in data.stars.iter_mut().zip(old.stars) {
            let len = dest.len().min(src.len());
            dest[..len].copy_from_slice(&src[..len]);
        }
        Some(data)
    }

    fn expand_slots<const N: usize>(bytes: &[u8]) -> Option<Self> {
        let old = bincode::deserialize::<SaveEnvelope<SaveDataV9<N>>>(bytes)
            .ok()?
            .data;
        Some(Self::migrate_slots(old))
    }

    fn migrate_slots<const N: usize>(old: SaveDataV9<N>) -> Self {
        let mut data = Self {
            settings: old.settings,
            age_tier: old.age_tier,
            board_mode: old.board_mode,
            difficulty: old.difficulty,
            ..Self::default()
        };
        data.high_scores[..N].copy_from_slice(&old.high_scores);
        data.unlocked_levels[..N].copy_from_slice(&old.unlocked_levels);
        data.selected_levels[..N].copy_from_slice(&old.selected_levels);
        data
    }

    fn migrate_v3(old: SaveDataV3) -> Self {
        let mut data = Self::default();
        data.high_scores[..16].copy_from_slice(&old.high_scores);
        data.unlocked_levels[..16].copy_from_slice(&old.unlocked_levels);
        data.selected_levels[..16].copy_from_slice(&old.selected_levels);
        data.settings = old.settings;
        data.age_tier = old.age_tier;
        data
    }

    fn migrate_v2(old: SaveDataV2) -> Self {
        // 从 default() 起步，益智那 8 个新槽才会拿到「解锁第 1 关」而不是 0。
        let mut data = Self::default();
        data.high_scores[..8].copy_from_slice(&old.high_scores);
        data.unlocked_levels[..8].copy_from_slice(&old.unlocked_levels);
        data.selected_levels[..8].copy_from_slice(&old.selected_levels);
        data.settings = old.settings;
        data
    }

    fn migrate_legacy(legacy: LegacySaveData) -> Self {
        let volume = legacy.volume.clamp(0.0, 1.0);
        let mut data = Self::default();
        data.high_scores[..8].copy_from_slice(&legacy.high_scores);
        data.unlocked_levels[..8].copy_from_slice(&legacy.unlocked_levels);
        data.selected_levels[..8].copy_from_slice(&legacy.unlocked_levels);
        data.settings.music_volume = volume;
        data.settings.sfx_volume = volume;
        data
    }

    pub(super) fn level_stars(&self, session: &GameSession) -> u8 {
        self.stars[session.kind.index()][session.level as usize - 1]
    }

    pub(super) fn record_challenge(&mut self, session: &GameSession, goals: Goals) {
        let i = session.kind.index();
        self.high_scores[i] = self.high_scores[i].max(session.score);
        if session.won {
            let next = (session.level + 1).min(session.kind.max_level());
            self.unlocked_levels[i] = self.unlocked_levels[i].max(next);
            self.stars[i][session.level as usize - 1] |= goals.mask;
        }
    }

    pub(super) fn store(&self) {
        let envelope = SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data: self.clone(),
        };
        if let Ok(bytes) = bincode::serialize(&envelope) {
            let path = save_path();
            let temporary = path.with_extension("tmp");
            if fs::write(&temporary, &bytes).is_ok() && fs::rename(&temporary, &path).is_ok() {
                return;
            }
            let _ = fs::write(path, bytes);
            let _ = fs::remove_file(temporary);
        }
    }

    fn sanitize(&mut self) {
        self.settings.sanitize();
        for (index, kind) in GameKind::ALL.iter().copied().enumerate() {
            let max = kind.max_level();
            self.unlocked_levels[index] = self.unlocked_levels[index].clamp(1, max);
            self.stars[index].resize(max as usize, 0);
            for (level, stars) in self.stars[index].iter_mut().enumerate() {
                *stars = if kind.has_challenges()
                    && level < self.unlocked_levels[index] as usize
                    && *stars & 1 != 0
                {
                    *stars & 7
                } else {
                    0
                };
            }
            self.selected_levels[index] = self.selected_levels[index]
                .clamp(1, self.unlocked_levels[index]);
        }
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;
    use crate::common::settings::{DisplayMode, GameplayProfile};

    fn v2_bytes(data: SaveDataV2) -> Vec<u8> {
        bincode::serialize(&SaveEnvelopeV2 {
            magic: SAVE_MAGIC,
            version: 2,
            data,
        })
        .expect("v2 test data should serialize")
    }

    fn v2_sample() -> SaveDataV2 {
        SaveDataV2 {
            high_scores: [11, 22, 33, 44, 55, 66, 77, 88],
            unlocked_levels: [2; 8],
            selected_levels: [2; 8],
            settings: UserSettings {
                music_volume: 0.7,
                sfx_volume: 0.5,
                ..default()
            },
        }
    }

    #[test]
    fn legacy_save_migrates_progress_and_volume() {
        let legacy = LegacySaveData {
            high_scores: [42; 8],
            unlocked_levels: [3; 8],
            volume: 0.4,
        };
        let bytes = bincode::serialize(&legacy).expect("legacy test data should serialize");
        let migrated = SaveData::decode(&bytes).expect("legacy save should migrate");
        assert_eq!(&migrated.high_scores[..8], &[42, 42, 0, 42, 42, 42, 42, 42]);
        assert_eq!(migrated.unlocked_levels[GameKind::SuperMario.index()], 3);
        assert_eq!(migrated.selected_levels[0], 3);
        assert_eq!(migrated.settings.music_volume, 0.4);
        assert_eq!(migrated.settings.sfx_volume, 0.4);
    }

    #[test]
    fn current_envelope_round_trips_settings_and_all_52_slots() {
        let mut data = SaveData::default();
        assert_eq!(SAVE_SLOTS, 52);
        for (i, kind) in GameKind::ALL.iter().enumerate() {
            data.high_scores[i] = i as u32 + 1;
            data.unlocked_levels[i] = kind.max_level();
            data.selected_levels[i] = kind.max_level();
        }
        data.settings.display_mode = DisplayMode::Widescreen16x9;
        data.settings.gameplay_profile = GameplayProfile::Assist;
        data.age_tier = AgeTier::Senior;
        data.album.counts[11] = 2;
        data.stars[GameKind::Journey.index()][35] = 7;
        let envelope = SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data: &data,
        };
        let bytes = bincode::serialize(&envelope).expect("save envelope should serialize");
        let decoded = SaveData::decode(&bytes).expect("current save should decode");
        assert_eq!(decoded.high_scores, data.high_scores);
        assert_eq!(decoded.unlocked_levels, data.unlocked_levels);
        assert_eq!(decoded.selected_levels, data.selected_levels);
        assert_eq!(decoded.stars[GameKind::Journey.index()][35], 7);
        assert_eq!(decoded.album.counts[11], 2);
        assert_eq!(decoded.settings.display_mode, DisplayMode::Widescreen16x9);
        assert_eq!(decoded.settings.gameplay_profile, GameplayProfile::Assist);
        assert_eq!(decoded.age_tier, AgeTier::Senior);
    }

    #[test]
    fn rush_levels_above_ten_survive_a_save_and_reload() {
        let mut data = SaveData::default();
        for kind in [GameKind::Mine, GameKind::Rally] {
            data.unlocked_levels[kind.index()] = 20;
            data.selected_levels[kind.index()] = 19;
        }
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data,
        })
        .unwrap();
        let loaded = SaveData::decode(&bytes).unwrap();
        for kind in [GameKind::Mine, GameKind::Rally] {
            assert_eq!(loaded.unlocked_levels[kind.index()], 20);
            assert_eq!(loaded.selected_levels[kind.index()], 19);
        }
    }

    #[test]
    fn migration_clamps_mario_to_four_levels() {
        let legacy = LegacySaveData {
            high_scores: [0; 8],
            unlocked_levels: [10; 8],
            volume: 1.5,
        };
        let bytes = bincode::serialize(&legacy).expect("legacy test data should serialize");
        let migrated = SaveData::decode(&bytes).expect("legacy save should migrate");
        assert_eq!(migrated.unlocked_levels[GameKind::SuperMario.index()], 4);
        assert_eq!(migrated.settings.music_volume, 1.0);
    }

    #[test]
    fn corrupt_save_is_rejected() {
        assert!(SaveData::decode(b"not a baogames save").is_none());
    }

    #[test]
    fn v3_upgrade_preserves_all_progress_settings_and_age() {
        let old = SaveEnvelopeV3 {
            magic: SAVE_MAGIC, version: 3,
            data: SaveDataV3 {
                high_scores: std::array::from_fn(|i| 100 + i as u32),
                unlocked_levels: [3; 16], selected_levels: [2; 16],
                settings: UserSettings { music_volume: 0.3, ..default() },
                age_tier: AgeTier::Senior,
            },
        };
        let bytes = bincode::serialize(&old).expect("v3 fixture");
        let migrated = SaveData::decode(&bytes).expect("v3 migration");
        for i in 0..16 {
            assert_eq!(
                migrated.high_scores[i],
                if i == 2 { 0 } else { old.data.high_scores[i] }
            );
            assert_eq!(migrated.unlocked_levels[i], if i == 2 { 1 } else { 3 });
            assert_eq!(migrated.selected_levels[i], if i == 2 { 1 } else { 2 });
        }
        assert_eq!(&migrated.high_scores[16..], &[0; SAVE_SLOTS - 16]);
        assert_eq!(&migrated.unlocked_levels[16..], &[1; SAVE_SLOTS - 16]);
        assert_eq!(&migrated.selected_levels[16..], &[1; SAVE_SLOTS - 16]);
        assert_eq!(migrated.age_tier, AgeTier::Senior);
        assert_eq!(migrated.settings.music_volume, 0.3);
        assert!(SaveData::decode(&bytes[..bytes.len() - 2]).is_none());
    }

    #[test]
    fn v4_upgrade_keeps_the_last_puzzle_and_opens_every_board_mode() {
        let old = SaveDataV4 {
            high_scores: std::array::from_fn(|i| i as u32 + 20),
            unlocked_levels: [4; 26],
            selected_levels: [3; 26],
            settings: UserSettings {
                music_volume: 0.4,
                ..default()
            },
            age_tier: AgeTier::Senior,
        };
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 4,
            data: old,
        })
        .unwrap();
        let mut data = SaveData::decode(&bytes).unwrap();
        assert_eq!(
            (
                data.high_scores[25],
                data.selected_levels[25],
                data.unlocked_levels[25]
            ),
            (45, 3, 4)
        );
        assert_eq!(
            (data.settings.music_volume, data.age_tier),
            (0.4, AgeTier::Senior)
        );
        assert_eq!(data.board_mode, BoardMode::Learn);
        data.board_mode = BoardMode::Computer;
        data.difficulty = Difficulty::Expert;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data,
        })
        .unwrap();
        let loaded = SaveData::decode(&bytes).unwrap();
        assert_eq!(
            (loaded.board_mode, loaded.difficulty),
            (BoardMode::Computer, Difficulty::Expert)
        );
    }

    #[test]
    fn v5_progress_stays_in_place_and_new_games_round_trip() {
        let scores: [u32; 32] = std::array::from_fn(|i| 800 + i as u32);
        let old = SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 5,
            data: (
                scores,
                [5u8; 32],
                [3u8; 32],
                UserSettings {
                    music_volume: 0.25,
                    ..default()
                },
                AgeTier::Senior,
                BoardMode::Computer,
                Difficulty::Hard,
            ),
        };
        let bytes = bincode::serialize(&old).unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let mut data = SaveData::decode(&bytes).unwrap();
        assert_eq!(&GameKind::ALL[26..32], GameKind::BOARD);
        let mut expected = scores;
        expected[2] = 0;
        assert_eq!(&data.high_scores[..32], &expected);
        assert_eq!((data.unlocked_levels[25], data.selected_levels[25]), (5, 3));
        assert_eq!(data.settings.music_volume, 0.25);
        assert_eq!(data.age_tier, AgeTier::Senior);
        assert_eq!(data.board_mode, BoardMode::Computer);
        assert_eq!(data.difficulty, Difficulty::Hard);
        assert_eq!(&data.high_scores[32..], &[0; SAVE_SLOTS - 32]);
        assert_eq!(&data.unlocked_levels[32..], &[1; SAVE_SLOTS - 32]);
        assert_eq!(&data.selected_levels[32..], &[1; SAVE_SLOTS - 32]);
        let last = SAVE_SLOTS - 1;
        data.high_scores[last] = 700;
        data.unlocked_levels[last] = 10;
        data.selected_levels[last] = 9;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data,
        })
        .unwrap();
        let loaded = SaveData::decode(&bytes).unwrap();
        assert_eq!(loaded.high_scores[last], 700);
        assert_eq!(loaded.unlocked_levels[last], 10);
        assert_eq!(loaded.selected_levels[last], 9);
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn v6_retains_unchanged_games_and_settings_and_rejects_wrong_lengths() {
        let scores: Vec<u32> = (100..138).collect();
        let encode = |levels: usize| {
            bincode::serialize(&SaveEnvelope {
                magic: SAVE_MAGIC,
                version: 6,
                data: (
                    &scores,
                    vec![7u8; levels],
                    vec![5u8; 38],
                    UserSettings::default(),
                    AgeTier::Senior,
                    BoardMode::Computer,
                    Difficulty::Hard,
                ),
            })
            .unwrap()
        };
        assert!(SaveData::decode(&encode(37)).is_none());
        assert!(SaveData::decode(&encode(40)).is_none());
        let data = SaveData::decode(&encode(38)).unwrap();
        let mut expected = scores;
        expected[2] = 0;
        assert_eq!(&data.high_scores[..38], &expected);
        assert_eq!(GameKind::Shadows.index(), 37);
        assert_eq!((data.unlocked_levels[37], data.selected_levels[37]), (7, 5));
        assert_eq!(&data.high_scores[38..], &[0; SAVE_SLOTS - 38]);
        assert_eq!(&data.unlocked_levels[38..], &[1; SAVE_SLOTS - 38]);
        assert_eq!(&data.selected_levels[38..], &[1; SAVE_SLOTS - 38]);
        assert_eq!(data.age_tier, AgeTier::Senior);
        assert_eq!(data.board_mode, BoardMode::Computer);
        assert_eq!(data.difficulty, Difficulty::Hard);
    }

    #[test]
    fn v7_preserves_unchanged_games_and_settings() {
        let mut old = SaveDataV9::<40> {
            high_scores: std::array::from_fn(|i| 100 + i as u32),
            unlocked_levels: [1; 40],
            selected_levels: [1; 40],
            settings: UserSettings::default(),
            age_tier: AgeTier::Senior,
            board_mode: BoardMode::Local,
            difficulty: Difficulty::Hard,
        };
        old.unlocked_levels[38..].fill(20);
        old.selected_levels[38..].copy_from_slice(&[17, 19]);
        old.settings.music_volume = 0.25;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 7,
            data: &old,
        })
        .unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let data = SaveData::decode(&bytes).unwrap();
        assert_eq!(GameKind::Rally.index(), 39);
        old.high_scores[2] = 0;
        assert_eq!(&data.high_scores[..38], &old.high_scores[..38]);
        assert_eq!(&data.unlocked_levels[..38], &old.unlocked_levels[..38]);
        assert_eq!(&data.selected_levels[..38], &old.selected_levels[..38]);
        assert_eq!(&data.high_scores[38..], &[0; SAVE_SLOTS - 38]);
        assert_eq!(&data.unlocked_levels[38..], &[1; SAVE_SLOTS - 38]);
        assert_eq!(&data.selected_levels[38..], &[1; SAVE_SLOTS - 38]);
        assert_eq!(data.settings.music_volume, 0.25);
        assert_eq!(data.age_tier, AgeTier::Senior);
        assert_eq!(data.board_mode, BoardMode::Local);
        assert_eq!(data.difficulty, Difficulty::Hard);
    }

    #[test]
    fn v11_keeps_blocks_and_island_stars_when_adding_a_new_adventure() {
        let mut stars = vec![[0u8; 20]; 51];
        stars[39][19] = 7;
        let mut levels = vec![3u8; 51];
        levels[39] = 20;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 11,
            data: (
                vec![128u32; 51],
                levels.clone(),
                levels,
                UserSettings::default(),
                AgeTier::Senior,
                BoardMode::Computer,
                Difficulty::Hard,
                stars,
            ),
        })
        .unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let data = SaveData::decode(&bytes).unwrap();
        assert_eq!(data.high_scores.len(), 52);
        assert_eq!(data.stars[39][19], 7);
        assert_eq!(data.high_scores[50..], [128, 0]);
        assert_eq!(data.selected_levels[50..], [3, 1]);
    }

    #[test]
    fn v10_adds_an_empty_slot_and_keeps_all_stars() {
        let mut scores = vec![111u32; 50];
        scores[49] = 630;
        let mut stars = vec![[0u8; 20]; 50];
        stars[49][5] = 7;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 10,
            data: (
                scores,
                vec![7u8; 50],
                vec![5u8; 50],
                UserSettings::default(),
                AgeTier::Senior,
                BoardMode::Computer,
                Difficulty::Hard,
                stars,
            ),
        })
        .unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let data = SaveData::decode(&bytes).unwrap();
        assert_eq!(data.high_scores.len(), 52);
        assert_eq!(data.high_scores[49..], [630, 0, 0]);
        assert_eq!(data.stars[49][5], 7);
        assert_eq!(data.unlocked_levels[49..], [7, 1, 1]);
        assert_eq!(data.selected_levels[49..], [5, 1, 1]);
        assert_eq!(data.age_tier, AgeTier::Senior);
    }

    #[test]
    fn v9_keeps_all_scores_and_levels_then_current_format_round_trips_stars() {
        let old = SaveDataV9::<50> {
            high_scores: std::array::from_fn(|i| 321 + i as u32),
            unlocked_levels: std::array::from_fn(|i| GameKind::ALL[i].max_level()),
            selected_levels: std::array::from_fn(|i| GameKind::ALL[i].max_level()),
            settings: UserSettings {
                music_volume: 0.25,
                ..Default::default()
            },
            age_tier: AgeTier::Senior,
            board_mode: BoardMode::Computer,
            difficulty: Difficulty::Hard,
        };
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 9,
            data: &old,
        })
        .unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let mut data = SaveData::decode(&bytes).unwrap();
        assert_eq!(data.high_scores[..50], old.high_scores);
        assert_eq!(data.unlocked_levels[..50], old.unlocked_levels);
        assert_eq!(data.selected_levels[..50], old.selected_levels);
        assert_eq!(data.settings.music_volume, 0.25);
        assert!(data.stars.iter().flatten().all(|&n| n == 0));
        let i = GameKind::Mine.index();
        data.stars[i][19] = 5;
        data.stars[i][18] = 255;
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: SAVE_VERSION,
            data,
        })
        .unwrap();
        let loaded = SaveData::decode(&bytes).unwrap();
        assert_eq!(&loaded.stars[i][18..], &[7, 5]);
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn v8_replaces_only_the_three_retired_games_and_preserves_island_progress() {
        let mut old = SaveDataV9::<43> {
            high_scores: std::array::from_fn(|i| 200 + i as u32),
            unlocked_levels: [1; 43],
            selected_levels: [1; 43],
            settings: UserSettings::default(),
            age_tier: AgeTier::Senior,
            board_mode: BoardMode::Computer,
            difficulty: Difficulty::Expert,
        };
        old.unlocked_levels[38..].copy_from_slice(&[20, 19, 8, 9, 10]);
        old.selected_levels[38..].copy_from_slice(&[18, 15, 7, 5, 9]);
        let bytes = bincode::serialize(&SaveEnvelope {
            magic: SAVE_MAGIC,
            version: 8,
            data: &old,
        })
        .unwrap();
        assert!(SaveData::decode(&bytes[..bytes.len() - 1]).is_none());
        let data = SaveData::decode(&bytes).unwrap();
        for i in 0..SAVE_SLOTS {
            if i == 2 || i == 38 || i == 39 || i >= 43 {
                assert_eq!(data.high_scores[i], 0);
                assert_eq!(data.unlocked_levels[i], 1);
                assert_eq!(data.selected_levels[i], 1);
            } else {
                assert_eq!(data.high_scores[i], old.high_scores[i]);
                assert_eq!(data.unlocked_levels[i], old.unlocked_levels[i]);
                assert_eq!(data.selected_levels[i], old.selected_levels[i]);
            }
        }
        assert_eq!(data.age_tier, AgeTier::Senior);
        assert_eq!(data.board_mode, BoardMode::Computer);
        assert_eq!(data.difficulty, Difficulty::Expert);
    }

    #[test]
    fn v2_save_migrates_into_the_first_eight_slots() {
        let migrated = SaveData::decode(&v2_bytes(v2_sample())).expect("v2 save should migrate");
        assert_eq!(&migrated.high_scores[..8], &[11, 22, 0, 44, 55, 66, 77, 88]);
        assert_eq!(&migrated.high_scores[8..], &[0u32; SAVE_SLOTS - 8]);
        // 新槽必须是「已解锁第 1 关」，不是 0 —— 0 会让卡带墙显示 0/10 且进不去。
        assert_eq!(&migrated.unlocked_levels[8..], &[1u8; SAVE_SLOTS - 8]);
        assert_eq!(&migrated.selected_levels[8..], &[1u8; SAVE_SLOTS - 8]);
        assert_eq!(migrated.age_tier, AgeTier::default());
    }

    /// 回归测试：v2 信封有 200+ 字节，如果被 44 字节的 1.x 结构解走，`volume`
    /// 会落在 `unlocked_levels` 的字节上、clamp 后约等于 0，玩家音量凭空归零。
    #[test]
    fn v2_save_is_never_read_as_a_1x_save() {
        let migrated = SaveData::decode(&v2_bytes(v2_sample())).expect("v2 save should migrate");
        assert_eq!(migrated.settings.music_volume, 0.7);
        assert_eq!(migrated.settings.sfx_volume, 0.5);
    }

    /// 未来版本的存档不许被当前构建猜着读。
    #[test]
    fn unknown_version_is_rejected() {
        let mut bytes = v2_bytes(v2_sample());
        bytes[4] = 99;
        assert!(SaveData::decode(&bytes).is_none());
    }

    /// `LegacySaveData` 分支靠精确长度兜底，任何更长的缓冲都不该走进去。
    #[test]
    fn oversized_headerless_buffer_is_rejected() {
        let mut bytes = vec![0u8; LEGACY_SAVE_LEN + 16];
        bytes[0] = 1;
        assert!(SaveData::decode(&bytes).is_none());
    }

    /// `SaveDataV2` 里内嵌的是**活的** `UserSettings`。它一旦改结构，v2 老档就
    /// 解不出来了。这条断言会先红，逼着做一次自觉的决定（冻一份 V2 快照）。
    #[test]
    fn user_settings_wire_size_is_pinned() {
        let size = bincode::serialized_size(&UserSettings::default())
            .expect("settings should serialize");
        assert_eq!(size, 162, "UserSettings 结构变了，v2 存档迁移会失效");
    }

    /// 前 8 个槽位是存档兼容性契约，新游戏只能往后追加。
    #[test]
    fn classic_slots_are_frozen() {
        assert_eq!(
            &GameKind::CLASSIC[..8],
            &[
                GameKind::Tank,
                GameKind::BombMaze,
                GameKind::Escort,
                GameKind::SuperMario,
                GameKind::Contra,
                GameKind::BubbleBobble,
                GameKind::MemoryMatch,
                GameKind::Sokoban,
            ]
        );
        assert_eq!(&GameKind::ALL[..8], &GameKind::CLASSIC[..8]);
    }

    /// 分栏和存档包含同一组游戏，只有 ALL 的顺序与槽位一一对应。
    #[test]
    fn all_categories_match_save_indices() {
        let mut joined: Vec<GameKind> = GameKind::CLASSIC
            .iter()
            .chain(GameKind::PUZZLE.iter())
            .chain(GameKind::BOARD.iter())
            .copied()
            .collect();
        joined.sort_by_key(|kind| kind.index());
        assert_eq!(GameKind::ALL, joined.as_slice());
        for (slot, kind) in GameKind::ALL.iter().copied().enumerate() {
            assert_eq!(kind.index(), slot, "{} 的槽位对不上", kind.title());
        }
    }

    #[test]
    fn category_routes_every_game_to_exactly_one_tab() {
        for kind in GameKind::ALL.iter().copied() {
            assert!(kind.category().games().contains(&kind));
            assert_eq!(
                GameCategory::ALL
                    .iter()
                    .filter(|c| c.games().contains(&kind))
                    .count(),
                1
            );
        }
    }
}

#[derive(Resource)]
pub(super) struct GameSession {
    pub(super) kind: GameKind,
    pub(super) level: u8,
    pub(super) score: u32,
    pub(super) lives: i32,
    pub(super) paused: bool,
    pub(super) finished: bool,
    pub(super) won: bool,
    pub(super) status: String,
}

#[derive(Component, Clone, Copy)]
pub(super) struct MenuEntity;

#[derive(Component, Clone, Copy)]
pub(super) struct GameEntity;

#[derive(Component, Deref, DerefMut)]
pub(super) struct Velocity(pub(super) Vec2);

#[derive(Component)]
pub(super) struct Collider {
    pub(super) size: Vec2,
}

#[derive(Component)]
pub(super) struct Lifetime(pub(super) Timer);
