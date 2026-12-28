use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    (
        "失落的航海图",
        "海獭船长发现一张旧海图。拿到宝箱后回到帆船。",
    ),
    ("珊瑚港", "金锁宝箱要先用声波解封。拾取宝箱能加快声波恢复。"),
    (
        "发光的触手",
        "水母守在礁石间。靠近时发出声波，让它暂时沉睡。",
    ),
    (
        "海底来信",
        "信里说有一颗珍珠。带回粉色贝壳还能获得额外奖励。",
    ),
    ("沉船湾", "沉船的货物散落在两边，记得给返航留足氧气。"),
    ("海底古城", "潜到古城寻找星图。按住推进键会多消耗氧气。"),
    ("月亮井", "水母游进了月亮井，趁声波还在赶快通过。"),
    ("遗迹深处", "石柱后出现一条新路。绕一圈，把宝箱都带回船上。"),
    ("夜光海", "每解开一把金锁补一秒氧气。找好两处蓝气泡再下潜。"),
    ("船长的宝藏", "最后一块海图就在这里。带着全部宝箱平安返航！"),
];

pub(super) const DOCK: Vec2 = Vec2::new(0., 161.);
pub(super) const AIR: u16 = 1200;
pub(super) const PULSE: u16 = 180;

pub(super) struct Chest {
    pub pos: Vec2,
    pub locked: bool,
}

pub(super) struct Jelly {
    pub pos: Vec2,
    pub asleep: u16,
}

pub(super) struct Dive {
    pub pos: Vec2,
    pub facing_left: bool,
    pub air: u16,
    pub pulse: u16,
    pub hurt: u8,
    pub chests: Vec<Chest>,
    pub origin: Vec2,
    pub ping: u8,
    pub current: Option<(f32, f32)>,
    pub total: usize,
    pub pearl: Option<Vec2>,
    pub bubbles: Vec<Vec2>,
    pub jellies: Vec<Jelly>,
}

impl Dive {
    pub fn new(level: u8) -> Self {
        let count = 1 + (level as usize).div_ceil(2);
        let spots = [
            (-251., -139.),
            (-84., -112.),
            (106., -159.),
            (245., -78.),
            (204., 72.),
            (-191., 50.),
            (13., -6.),
            (-278., -12.),
        ];
        let chests = (0..count)
            .map(|i| {
                let (x, y) = spots[(i * 3 + level as usize - 1) % spots.len()];
                Chest {
                    pos: Vec2::new(x, y),
                    locked: level >= 2 && (i % 2 == 0 || level >= 9),
                }
            })
            .collect();
        let jellies = (0..1 + level / 2)
            .map(|_| Jelly {
                pos: Vec2::ZERO,
                asleep: 0,
            })
            .collect();
        Self {
            pos: DOCK - Vec2::Y * 68.,
            facing_left: false,
            air: AIR,
            pulse: 0,
            hurt: 0,
            chests,
            origin: Vec2::ZERO,
            ping: 0,
            current: None,
            total: count,
            pearl: (level >= 4).then_some(Vec2::new(272., -157.)),
            bubbles: vec![Vec2::new(-113., 32.), Vec2::new(136., -48.)],
            jellies,
        }
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession, frame: u32) -> Option<SfxKind> {
        let mut sound = None;
        let dir = c.direction(self.pos);
        let boost = c.held && dir != Vec2::ZERO;
        if dir.x.abs() > 0.1 {
            self.facing_left = dir.x < 0.;
        }
        // 潮流会在水柱内反向，逆流推进能脱身，顺流时可以省氧。
        if s.level >= 3 {
            let x = if s.level.is_multiple_of(2) { 81. } else { -81. };
            let tide = (frame as f32 * 0.022).sin() * (1.25 + s.level as f32 * 0.12);
            self.current = Some((x, tide));
            if (self.pos.x - x).abs() < 48. {
                self.pos.y += tide;
            }
        }
        self.pos = (self.pos + dir * if boost { 4.6 } else { 3.1 })
            .clamp(Vec2::new(-310., -171.), Vec2::new(310., 178.));
        self.air = self.air.saturating_sub(if boost { 2 } else { 1 });
        self.hurt = self.hurt.saturating_sub(1);
        self.pulse = self.pulse.saturating_sub(1);
        self.ping = self.ping.saturating_sub(1);
        if c.secondary && self.pulse == 0 {
            self.pulse = PULSE;
            self.origin = self.pos;
            self.ping = 32;
            for chest in &mut self.chests {
                if chest.locked && self.pos.distance(chest.pos) < 143. {
                    chest.locked = false;
                    self.air = (self.air + 60).min(AIR);
                }
            }
            sound = Some(SfxKind::Powerup);
        }
        for (i, jelly) in self.jellies.iter_mut().enumerate() {
            jelly.asleep = jelly.asleep.saturating_sub(1);
            let a = frame as f32 * (0.012 + 0.001 * s.level as f32) + i as f32 * 1.73;
            jelly.pos = Vec2::new(
                258. * a.sin(),
                -117. + i as f32 * 44. + 26. * (a * 1.6).cos(),
            );
            let d = self.pos.distance(jelly.pos);
            if self.pulse == PULSE && d < 143. {
                jelly.asleep = 138;
            }
            if d < 37. && jelly.asleep == 0 && self.hurt == 0 {
                self.air = self.air.saturating_sub(162);
                self.hurt = 72;
                sound = Some(SfxKind::Hit);
            }
        }
        let touching = |pos: &Vec2| pos.distance(self.pos) < 37.;
        if let Some(i) = self.bubbles.iter().position(touching) {
            self.air = (self.air + 360).min(AIR);
            self.bubbles.swap_remove(i);
            sound = Some(SfxKind::Powerup);
        }
        if let Some(i) = self
            .chests
            .iter()
            .position(|c| !c.locked && touching(&c.pos))
        {
            self.pulse = self.pulse.saturating_sub(75);
            self.chests.swap_remove(i);
            s.score += 250;
            sound = Some(SfxKind::Coin);
        }
        if self.pearl.as_ref().is_some_and(touching) {
            self.pearl = None;
            s.score += 500;
            sound = Some(SfxKind::Match);
        }
        if self.air == 0 {
            s.finished = true;
            s.status = "氧气用尽，下次沿途收集蓝气泡".into();
        } else if self.pos.distance(DOCK) < 40. && self.chests.is_empty() {
            s.won = true;
            s.finished = true;
            s.score += u32::from(self.air) / 2;
            let result = if s.level == 10 {
                "海图拼齐了"
            } else {
                "平安返航"
            };
            s.status = format!("{result}   ·   {} 箱   ·   {} 分", self.total, s.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn a_sealed_chest_needs_sonar_and_an_out_of_range_pulse_cannot_open_it() {
        let mut d = Dive::new(5);
        let mut s = session(GameKind::Dive, 5);
        let pulse = Controls {
            secondary: true,
            ..default()
        };
        let target = d.chests.iter().find(|c| c.locked).expect("有封印宝箱").pos;
        d.pos = -target;
        d.step(pulse, &mut s, 1);
        d.pos = target;
        d.step(pulse, &mut s, 2);
        assert!(d.chests.iter().any(|c| c.pos == target && c.locked));
        d.pulse = 0;
        d.air = 420;
        d.step(pulse, &mut s, 3);
        assert_eq!(d.air, 479);
        assert!(!d.chests.iter().any(|c| c.pos == target));
    }

    #[test]
    fn collecting_every_chest_and_returning_is_possible_at_each_depth() {
        for (level, mouse) in (1..=10).flat_map(|level| [(level, false), (level, true)]) {
            let mut d = Dive::new(level);
            let mut s = session(GameKind::Dive, level);
            for frame in 1..=1800 {
                let target = d
                    .chests
                    .iter()
                    .min_by(|a, b| d.pos.distance(a.pos).total_cmp(&d.pos.distance(b.pos)));
                let unlock =
                    target.is_some_and(|chest| chest.locked && chest.pos.distance(d.pos) < 129.);
                let mut target = target.map_or(DOCK, |chest| chest.pos);
                // 推进耗氧更快，半罐以下先绕到最近的一次性补给点。
                if d.air < AIR / 2
                    && let Some(&bubble) = d
                        .bubbles
                        .iter()
                        .min_by(|a, b| d.pos.distance(**a).total_cmp(&d.pos.distance(**b)))
                {
                    target = bubble;
                }
                let sonar = d
                    .jellies
                    .iter()
                    .any(|j| j.asleep == 0 && j.pos.distance(d.pos) < 96.);
                d.step(
                    Controls {
                        movement: target - d.pos,
                        target: mouse.then_some(target),
                        held: mouse,
                        secondary: d.pulse == 0 && (unlock || sonar),
                        ..default()
                    },
                    &mut s,
                    frame,
                );
                if s.finished {
                    break;
                }
            }
            assert!(
                s.won && d.chests.is_empty() && d.pos.distance(DOCK) < 40.,
                "第 {level} 关，鼠标推进 {mouse}，剩余 {} 箱，{} 个补给点",
                d.chests.len(),
                d.bubbles.len()
            );
        }
    }

    #[test]
    fn air_is_finite_and_each_bubble_can_be_used_once() {
        let mut d = Dive::new(2);
        let mut s = session(GameKind::Dive, 2);
        d.air = 300;
        d.pos = d.bubbles[0];
        d.step(default(), &mut s, 1);
        assert_eq!(d.air, 659);
        d.step(default(), &mut s, 2);
        assert_eq!(d.air, 658);
        d.pos = DOCK;
        d.air = 1;
        d.step(default(), &mut s, 3);
        assert!(s.finished && !s.won);
    }
}
