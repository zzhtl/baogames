//! 赛段的弯度、宽度和路面物件同时供驾驶模拟与透视绘制使用。
use std::f32::consts::PI;

pub(super) const LAPS: u8 = 2;
pub(super) const PAD_HALF: f32 = 0.28;

// 名称、远景、赛段。正右负左，0 直道，1 缓弯，2 长弯，3 短弯，4 发卡弯，5 窄桥。
const TRACKS: [(&str, u8, &[i8]); 20] = [
    ("青草起跑线", 1, &[1, -1, 0, -1, 1, -1]),
    ("落日长坡", 3, &[-1, -2, 1, 0, 2, -1]),
    ("松林蛇道", 1, &[1, -3, 3, -1, 2, -1, 1]),
    ("水晶洞口", 2, &[-2, 1, 3, -3, -2, 0, 1]),
    ("云端小桥", 3, &[1, -2, 5, -1, 3, -3, 1]),
    ("城门回旋", 4, &[-1, 4, 0, -2, 1, -4, 1]),
    ("溪谷双桥", 1, &[2, -5, -3, 3, 5, -2, -1]),
    ("钟乳石廊", 2, &[-1, 3, -3, 4, -1, -3, 3, 2]),
    ("暮光折返", 3, &[1, -4, 1, 5, -2, -4, 0, 1]),
    ("古堡环线", 4, &[2, 3, -3, -4, -5, 1, 4, -2]),
    ("竹林九曲", 1, &[-1, 3, -3, 5, -4, 3, -3, 2, 1]),
    ("矿洞之字坡", 2, &[1, -3, 3, -3, 4, -5, -2, 4, 0]),
    ("霞光栈桥", 3, &[-2, -5, 4, -1, 5, 3, -3, -4, 2]),
    ("塔楼双环", 4, &[1, 4, 2, -4, -4, 0, 3, -3, 5]),
    ("山脊连弯", 1, &[-1, 3, -3, -4, 3, -3, 2, 5, -4, 1]),
    ("深谷回声", 2, &[2, -4, -3, 3, -5, 4, -2, 3, -3, 4]),
    ("飞虹三桥", 3, &[-1, 5, -4, 3, -5, 3, -3, 4, 5, -2]),
    ("城墙急转", 4, &[1, -4, 4, -3, 3, 2, -5, -4, 4, -1]),
    ("峡谷追风", 2, &[-2, 3, -3, 4, 5, -4, 3, -3, 4, -5, 1]),
    ("云海冠军赛", 3, &[1, 4, -5, 3, -3, -4, 2, -4, 5, -3, 4, -1]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Frost,
    Umbrella,
    Flame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Object {
    Pad,
    Rock,
    Pickup(Item),
}

pub(super) struct Mark {
    pub at: f32,
    pub x: f32,
    pub object: Object,
}

struct Section {
    start: f32,
    length: f32,
    bend: f32,
    bridge: bool,
}

pub(super) struct Track {
    pub name: &'static str,
    pub horizon: u8,
    pub length: f32,
    pub marks: Vec<Mark>,
    sections: Vec<Section>,
}

impl Track {
    pub fn new(level: u8) -> Self {
        let (name, horizon, layout) = TRACKS[usize::from(level - 1)];
        let mut length = 0.;
        let mut sections = Vec::new();
        for &code in layout {
            let (meters, strength) = match code.abs() {
                0 => (96., 0.),
                1 => (88., 1.),
                2 => (114., 1.1),
                3 => (58., 1.2),
                4 => (78., 1.55),
                5 => (92., 0.65),
                _ => unreachable!(),
            };
            sections.push(Section {
                start: length,
                length: meters,
                bend: strength * f32::from(code.signum()),
                bridge: code.abs() == 5,
            });
            length += meters;
        }

        let mut marks = Vec::new();
        for lap in 0..LAPS {
            for (i, section) in sections.iter().enumerate() {
                let mut place = |phase, x, object| {
                    let at = f32::from(lap) * length + section.start + section.length * phase;
                    marks.push(Mark { at, x, object });
                };
                let inside = 0.54 * section.bend.signum();
                let n = i + usize::from(level);
                // 弯道入口在加速带与道具之间选线，第二圈换一组道具。
                place(0.24, if i == 0 { 0. } else { -inside }, Object::Pad);
                if i % 2 == 0 {
                    let item = [Item::Frost, Item::Umbrella, Item::Flame]
                        [(i / 2 + usize::from(lap) + usize::from(level - 1)) % 3];
                    let (phase, x) = if i == 0 { (0.63, 0.) } else { (0.24, inside) };
                    place(phase, x, Object::Pickup(item));
                }
                if i == layout.len() - 1 || (level >= 3 && i % 2 == 1) || (level >= 8 && i > 0) {
                    if level >= 11 && n.is_multiple_of(3) {
                        place(0.72, 0., Object::Rock);
                        place(0.72, -inside, Object::Rock);
                    } else {
                        place(0.72, [0., -inside, inside][n % 3], Object::Rock);
                    }
                }
            }
        }
        Self {
            name,
            horizon,
            length,
            sections,
            marks,
        }
    }

    // 横向物件坐标以所在位置的路宽为准，窄桥两端平滑收拢。
    pub fn profile(&self, at: f32) -> (f32, f32) {
        let d = at.rem_euclid(self.length);
        let part = self
            .sections
            .iter()
            .rev()
            .find(|s| d >= s.start)
            .expect("首段从零开始");
        let phase = (d - part.start) / part.length;
        let turn = part.bend * (((phase - 0.12) / 0.76).clamp(0., 1.) * PI).sin();
        let width = if part.bridge {
            1. - 0.32 * (phase.min(1. - phase) * 4.).min(1.)
        } else {
            1.
        };
        (turn, width)
    }
}
