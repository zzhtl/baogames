pub const PLAY_W: f32 = 480.0;
pub const PLAY_H: f32 = 520.0;
pub const PLAY_OFFSET_X: f32 = -120.0;
pub const PLAY_LEFT: f32 = PLAY_OFFSET_X - PLAY_W * 0.5;
pub const PLAY_RIGHT: f32 = PLAY_OFFSET_X + PLAY_W * 0.5;
pub const PLAY_TOP: f32 = PLAY_H * 0.5;
pub const PLAY_BOTTOM: f32 = -PLAY_H * 0.5;

pub const BUBBLE_R: f32 = 18.0;
pub const BUBBLE_D: f32 = 36.0;
pub const ROW_H: f32 = 31.1769;
pub const COLS_EVEN: i32 = 12;
pub const COLS_ODD: i32 = 11;
pub const ROWS_MAX: usize = 14;
pub const TOP_PAD: f32 = 14.0;
pub const DEAD_Y: f32 = PLAY_BOTTOM + 70.0;

pub const CANNON_X: f32 = PLAY_OFFSET_X;
pub const CANNON_Y: f32 = PLAY_BOTTOM + 28.0;
pub const SHOT_SPEED: f32 = 720.0;
pub const MAX_AIM: f32 = 1.36;
pub const AIM_SPEED: f32 = 1.7;
pub const AIM_DOT_COUNT: usize = 12;

pub const POP_LIFETIME: f32 = 0.22;
pub const SETTLE_LIFETIME: f32 = 0.12;
pub const FALL_GRAVITY: f32 = -780.0;

pub const Z_BUBBLE: f32 = 1.2;
pub const Z_FLYING: f32 = 1.5;
pub const Z_CANNON: f32 = 2.0;

pub const COLORS_BY_LEVEL: [u8; 11] = [3, 3, 4, 4, 4, 5, 5, 6, 6, 6, 6];
pub const GRID_LEFT: f32 = PLAY_OFFSET_X - COLS_EVEN as f32 * BUBBLE_R;
pub const PREVIEW_X: f32 = 236.;
pub const PREVIEW_Y: f32 = -165.;
pub const PREVIEW_W: f32 = 178.;
pub const PREVIEW_H: f32 = 90.;
pub const SHOTS_TO_DESCEND_BY_LEVEL: [i32; 11] = [12, 12, 11, 10, 10, 9, 9, 8, 8, 7, 6];

// 同一数字代表同色，开局的两种备选色分别是 0 和 1。每局重新配色并随机左右翻转。
pub const FORMATIONS: [(&str, &[&str]); 10] = [
    ("珊瑚湾", &["..0011221100", "..022.221..", "...00..11..."]),
    (
        "双鱼",
        &[".2233..3322.", ".20.....02.", ".331...133..", "..00...11.."],
    ),
    (
        "吊灯",
        &[
            "..22....33..",
            "..22....33.",
            "..1.....0...",
            ".332...223.",
            ".00.....11..",
        ],
    ),
    (
        "彩虹桥",
        &[
            ".2211330011.",
            ".33.....22.",
            ".3.......2..",
            ".002211330.",
            ".11.23..00..",
        ],
    ),
    (
        "双风铃",
        &[
            ".2233..4411.",
            ".44.....33.",
            "..4......3..",
            ".322...004.",
            ".2332..4332.",
            "..00....11.",
        ],
    ),
    (
        "海星",
        &[
            "001122..3344",
            "..334..002.",
            "....4..0....",
            ".112233440.",
            ".22..43..33.",
            "..44...22..",
            "..00....11..",
        ],
    ),
    (
        "水晶洞",
        &[
            "1122.33.4455",
            ".33..4..22.",
            "..4.5500.2..",
            "..2..33..5.",
            ".224....335.",
            "..332...44.",
            ".44..22..33.",
            ".00.....11.",
        ],
    ),
    (
        "海马",
        &[
            "..2233.4455.",
            ".445...332.",
            "..2.....4...",
            ".223..0055.",
            "..113..4422.",
            "...44....3.",
            "..22....233.",
            ".554...322.",
            ".00......11.",
        ],
    ),
    (
        "吊桥",
        &[
            "1122.33.4455",
            ".00..3..22.",
            "..1..44..5..",
            ".332..1..2.",
            "..224.3.551.",
            "..44..3..3.",
            "...1..22.4..",
            "..22.44.55.",
            "..00....11..",
        ],
    ),
    (
        "深海城堡",
        &[
            "113322445500",
            ".55..3..11.",
            ".22.3443.22.",
            "..1..22..1.",
            ".334.15.244.",
            ".22..55..4.",
            "..5.3113.2..",
            ".443..3.552",
            "..32.55.23..",
            "..00...11..",
        ],
    ),
];
