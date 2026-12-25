//! 单程拉力赛。每段 150 米，0 跳台，±4 分岔，±1..3 为不同曲率的弯道。
use std::f32::consts::PI;

const SECTION: f32 = 150.;
const ROUTES: [(&str, &[i8]); 20] = [
    ("海湾试飞", &[0, 1, -1, 4, 0]),
    ("灯塔海峡", &[0, -4, 1, -2, 0]),
    ("晚霞大道", &[1, 0, -1, -4, 2, 0]),
    ("峡谷邮路", &[-2, 4, 0, 2, -1, -4]),
    ("风车半岛", &[0, -2, 1, -4, 2, 0]),
    ("观鲸栈桥", &[4, 1, 0, -2, 2, -4, 0]),
    ("长虹大桥", &[0, 2, -2, -4, 0, 3, -1]),
    ("极光之门", &[1, -4, 0, 3, -3, 4, 0]),
    ("蓝礁弯道", &[-1, 0, 2, -3, 4, 0, -4]),
    ("潮头列岛", &[0, 4, -2, 3, -2, 0, -3, 4]),
    ("天际快线", &[3, -1, 0, 4, 2, -4, -1, 0]),
    ("飞瀑回旋", &[0, -4, 2, -2, 0, 3, -4, 2]),
    ("航标群岛", &[-4, 0, 2, -3, 4, -2, 0, 1, -4]),
    ("白浪海堤", &[1, -3, 4, 0, -2, 3, 0, 4, -2]),
    ("赤岩空港", &[0, 3, -3, 4, 2, -4, 0, -1, 3]),
    ("日落中继站", &[4, -2, 0, 2, -3, 0, -4, 3, 0]),
    ("远洋飞廊", &[-3, 4, 0, -1, 2, 0, 3, -3, -4, 0]),
    ("破浪穿梭", &[0, 2, -4, 3, -2, 4, 0, -3, 2, -4]),
    ("云端追逐", &[-4, 3, 0, -3, 4, 2, 0, -2, 3, 0]),
    ("飞翼总决赛", &[0, -3, 4, 3, 0, -4, -3, 2, 4, 0, -2]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Pulse,
    Shield,
    Turbo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Object {
    Ramp,
    Ring,
    Barrier,
    Pickup(Item),
}

pub(super) struct Mark {
    pub at: f32,
    pub x: f32,
    pub object: Object,
}

impl Mark {
    pub fn half_width(&self) -> f32 {
        match self.object {
            Object::Ramp => 0.43,
            Object::Ring => 0.39,
            Object::Barrier | Object::Pickup(_) => 0.29,
        }
    }
}

pub(super) struct Track {
    pub name: &'static str,
    pub sunset: bool,
    pub length: f32,
    pub marks: Vec<Mark>,
    route: &'static [i8],
}

impl Track {
    pub fn new(level: u8) -> Self {
        let (name, route) = ROUTES[level as usize - 1];
        let mut marks = vec![];
        for (i, &segment) in route.iter().enumerate() {
            let mut place = |offset, x, object| {
                marks.push(Mark {
                    at: SECTION * i as f32 + offset,
                    x,
                    object,
                })
            };
            let side = f32::from(segment.signum());
            let item = [Item::Pulse, Item::Shield, Item::Turbo][(i + level as usize - 1) % 3];
            let lane = if (i + level as usize).is_multiple_of(2) {
                -0.45
            } else {
                0.45
            };
            match segment.abs() {
                0 => {
                    let x = if i == 0 || level <= 3 { 0. } else { lane };
                    place(14., x, Object::Pickup(item));
                    place(42., x, Object::Ramp);
                    place(79., x, Object::Ring);
                    place(92., 0., Object::Barrier);
                    place(111., if level < 6 { x } else { 0. }, Object::Ring);
                }
                4 => place(74., -0.62 * side, Object::Pickup(item)),
                _ => {
                    place(52., side * 0.48, Object::Pickup(item));
                    place(
                        99.,
                        if level < 5 { -side * 0.55 } else { lane },
                        Object::Barrier,
                    );
                }
            }
        }
        Self {
            name,
            sunset: (level - 1) % 4 >= 2,
            length: route.len() as f32 * SECTION,
            marks,
            route,
        }
    }

    // (弯度, 带符号的中央隔离带半宽)。正数的捷径在右边。
    pub fn profile(&self, at: f32) -> (f32, f32) {
        let Some(&code) = self.route.get((at / SECTION) as usize) else {
            return (0., 0.);
        };
        let phase = (at % SECTION / SECTION).max(0.);
        let side = f32::from(code.signum());
        if code.abs() == 4 {
            let split = ((phase.min(1. - phase) - 0.1) * 5.).clamp(0., 1.);
            (0., side * 0.31 * split)
        } else {
            (f32::from(code) * 0.52 * (phase * PI).sin(), 0.)
        }
    }
}
