//! 两圈山谷赛。方向沿路面切线为正，横向以赛道半宽为单位。
use super::Controls;
use super::track::{Item, LAPS, Object, PAD_HALF, Track};
use crate::common::audio::SfxKind;

pub(super) struct Kart {
    level: u8,
    pub track: Track,
    pub held: Option<Item>,
    pub effect: Option<(Item, f32)>,
    pub impact: f32,
    pub distance: f32,
    pub x: f32,
    pub speed: f32,
    pub steer: f32,
    pub time: f32,
    pub boost: f32,
    pub charge: f32,
    pub drifting: bool,
    pub rivals: [f32; 3],
}

impl Kart {
    pub fn new(level: u8) -> Self {
        Self {
            level,
            track: Track::new(level),
            held: None,
            effect: None,
            impact: 0.,
            distance: 0.,
            x: 0.,
            speed: 0.,
            steer: 0.,
            time: 0.,
            boost: 0.,
            charge: 100.,
            drifting: false,
            rivals: [6., 13., 20.],
        }
    }

    pub fn lap_length(&self) -> f32 {
        self.track.length
    }

    pub fn finish(&self) -> f32 {
        self.lap_length() * LAPS as f32
    }

    pub fn lap(&self) -> u8 {
        (1 + (self.distance / self.lap_length()) as u8).min(LAPS)
    }

    pub fn target(&self) -> usize {
        match self.level {
            1..=3 => 3,
            4..=7 => 2,
            _ => 1,
        }
    }

    pub fn target_label(&self) -> &'static str {
        match self.target() {
            1 => "第一名",
            2 => "前两名",
            _ => "前三名",
        }
    }

    pub fn rank(&self) -> usize {
        1 + self.rivals.iter().filter(|&&r| r > self.distance).count()
    }

    pub fn score(&self) -> u32 {
        self.distance as u32
            + (4 - self.rank()) as u32 * 300
            + (900. - 16. * self.time).max(0.) as u32
    }

    pub fn turn(&self, at: f32) -> f32 {
        self.track.profile(at).0
    }

    pub fn using(&self, item: Item) -> bool {
        self.effect.is_some_and(|(active, _)| active == item)
    }

    pub fn rival_x(&self, i: usize) -> f32 {
        [-0.56, 0.54, 0.0][i]
            + 0.14 * (self.time * 1.4 + 2. * i as f32).sin()
            + 0.16 * self.turn(self.rivals[i])
    }

    pub fn grass(&self) -> bool {
        self.x.abs() > 0.94 * self.track.profile(self.distance).1
    }

    pub fn step(&mut self, dt: f32, controls: Controls) -> Option<SfxKind> {
        let turn = self.turn(self.distance);
        let mut sound = None;
        self.impact = (self.impact - dt).max(0.);
        super::tick_effect(&mut self.effect, dt);
        if controls.use_item
            && let Some(item) = self.held.take()
        {
            let duration = match item {
                Item::Frost => 3.,
                Item::Umbrella => 5.,
                Item::Flame => 2.5,
            };
            self.effect = Some((item, duration));
            sound = Some(SfxKind::Powerup);
        }
        let off_road = self.grass() && !self.using(Item::Umbrella);
        self.steer = super::approach(self.steer, controls.steer, 6. * dt);
        self.drifting = controls.drift && self.steer * turn > 0.1 && !off_road && self.speed > 12.;
        self.boost = (self.boost - dt).max(0.);
        if self.drifting {
            self.charge = (self.charge + dt * 35.).min(100.);
        }
        if controls.secondary && self.charge >= 100. && !off_road {
            self.boost += 2.2;
            self.charge = 0.;
            sound = Some(SfxKind::Powerup);
        }
        let (top, acceleration) = if controls.brake {
            (10., 18.)
        } else if off_road {
            (11., 18.)
        } else if self.using(Item::Flame) {
            (46., 32.)
        } else if self.boost > 0. {
            (40., 22.)
        } else {
            (27., 14.)
        };
        self.speed = super::approach(self.speed, top, dt * acceleration);
        let push = if self.using(Item::Flame) {
            0.
        } else {
            (1.08 + 0.031 * self.level as f32) * turn * self.speed / 27.
        };
        let grip = if self.drifting { 2.1 } else { 1.55 };
        self.x = (self.x + (grip * self.steer - push) * dt).clamp(-1.12, 1.12);

        let before = self.distance;
        self.distance = (before + dt * self.speed).min(self.finish());
        // 冲线后停止计时和对手移动，最后一帧只算到玩家到达的时刻。
        let elapsed = (self.distance - before) / self.speed;
        self.time += elapsed;
        let rival_factor = if self.using(Item::Frost) { 0.5 } else { 1. };
        for (i, distance) in self.rivals.iter_mut().enumerate() {
            let cruise = 22.6 + i as f32 * 2.2 + self.level as f32 * 0.30;
            let pace = cruise + 1.5 * (self.time * 0.85 + 2. * i as f32).sin();
            *distance += elapsed * pace.min(4. + 12. * self.time) * rival_factor;
        }
        for mark in &self.track.marks {
            if !(before < mark.at && mark.at <= self.distance) {
                continue;
            }
            let x = self.x / self.track.profile(mark.at).1;
            if (x - mark.x).abs() > PAD_HALF {
                continue;
            }
            match mark.object {
                Object::Pad => {
                    self.boost += 0.85;
                    sound = Some(SfxKind::Powerup);
                }
                Object::Pickup(item) if self.held.is_none() => {
                    self.held = Some(item);
                    sound = Some(SfxKind::Coin);
                }
                Object::Rock if !self.using(Item::Umbrella) => {
                    self.speed *= 0.45;
                    self.boost = 0.;
                    self.impact = 0.75;
                    sound = Some(SfxKind::Hit);
                }
                _ => continue,
            }
            break;
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_track_has_a_distinct_sequence_of_bends() {
        let mut routes = std::collections::HashSet::new();
        for level in 1..=20 {
            let k = Kart::new(level);
            let route: [i8; 120] = std::array::from_fn(|i| {
                (k.turn(k.lap_length() * i as f32 / 120.) * 10.).round() as i8
            });
            assert!(routes.insert(route), "duplicate track {level}");
        }
    }

    #[test]
    fn keyboard_driving_can_win_every_track() {
        for level in 1..=20 {
            let mut k = Kart::new(level);
            let mut laps = 1;
            let mut frames = 0;
            let mut steer = 0.;
            while k.distance < k.finish() {
                // 每 0.2 秒看一次前方，向道具靠拢，绕开中间的石头。
                let react = frames % 12 == 0;
                if react {
                    let turn = k.turn(k.distance + k.speed * 0.1);
                    let mut target = 0.;
                    for m in &k.track.marks {
                        if m.at <= k.distance || m.at > k.distance + 27. {
                            continue;
                        }
                        match m.object {
                            Object::Pickup(_) => target = m.x,
                            Object::Rock if m.x == 0. => target = 0.5 * turn.signum(),
                            Object::Rock if m.x * target > 0. => target = -m.x,
                            _ => {}
                        }
                    }
                    let error = (target - k.x) * 4.
                        + if k.using(Item::Flame) {
                            0.
                        } else {
                            0.75 * turn
                        };
                    steer = if error.abs() < 0.17 {
                        0.
                    } else {
                        error.signum()
                    };
                }
                k.step(
                    1. / 60.,
                    Controls {
                        steer,
                        drift: true,
                        secondary: react
                            && k.boost <= 0.
                            && k.charge == 100.
                            && !k.using(Item::Flame),
                        use_item: react && k.held.is_some() && k.effect.is_none(),
                        ..Default::default()
                    },
                );
                frames += 1;
                laps = laps.max(k.lap());
                assert!(k.time < 75.);
            }
            assert_eq!(laps, LAPS);
            assert!(k.rank() <= k.target(), "track {level}, rank {}", k.rank());
        }
    }

    #[test]
    fn drifting_down_the_middle_and_boosting_is_not_enough_for_the_final() {
        let mut k = Kart::new(20);
        while k.distance < k.finish() {
            let error = k.turn(k.distance + k.speed * 0.1) - k.x * 3.;
            k.step(
                1. / 60.,
                Controls {
                    steer: if error.abs() < 0.17 {
                        0.
                    } else {
                        error.signum()
                    },
                    drift: true,
                    secondary: k.boost <= 0. && k.charge == 100.,
                    ..Default::default()
                },
            );
        }
        assert!(k.rank() > k.target());
    }

    #[test]
    fn idle_car_runs_onto_grass_and_loses() {
        for level in 1..=20 {
            let mut k = Kart::new(level);
            while k.distance < k.finish() {
                k.step(1. / 60., Controls::default());
            }
            assert!(k.rank() > k.target(), "track {level}, rank {}", k.rank());
        }
    }

    #[test]
    fn boost_requires_a_full_tank_and_drifting_in_the_turn_refills_it() {
        let mut k = Kart::new(1);
        let boost = Controls {
            secondary: true,
            ..Default::default()
        };
        k.step(1. / 60., boost);
        assert_eq!(k.charge, 0.);
        let remaining = k.boost;
        k.step(1. / 60., boost);
        assert!(k.boost < remaining);
        k.distance = k.lap_length() / 12.;
        k.speed = 27.;
        k.steer = -1.;
        k.step(
            1. / 60.,
            Controls {
                steer: -1.,
                drift: true,
                ..Default::default()
            },
        );
        assert_eq!(k.charge, 0.);
        k.steer = 1.;
        k.step(
            1. / 60.,
            Controls {
                steer: 1.,
                drift: true,
                ..Default::default()
            },
        );
        assert!(k.drifting && k.charge > 0.);
    }

    #[test]
    fn one_item_can_be_saved_then_used_and_frost_slows_only_rivals() {
        let mut k = Kart::new(1);
        for item in [Item::Frost, Item::Umbrella] {
            let mark = k
                .track
                .marks
                .iter()
                .find(|m| m.object == Object::Pickup(item))
                .unwrap();
            k.distance = mark.at - 0.01;
            k.x = mark.x;
            k.speed = 27.;
            k.step(1. / 60., Controls::default());
            assert_eq!(k.held, Some(Item::Frost));
            assert!(k.effect.is_none());
        }
        let mut normal = Kart::new(1);
        normal.distance = k.distance;
        normal.speed = k.speed;
        normal.time = k.time;
        normal.rivals = k.rivals;
        let start = k.rivals;
        k.step(
            1. / 60.,
            Controls {
                use_item: true,
                ..Default::default()
            },
        );
        normal.step(1. / 60., Controls::default());
        assert_eq!(k.held, None);
        assert!(k.using(Item::Frost));
        assert_eq!(k.speed, normal.speed);
        for (i, at) in start.iter().enumerate() {
            assert!(((k.rivals[i] - at) * 2. - (normal.rivals[i] - at)).abs() < 0.001);
        }
        for _ in 0..181 {
            k.step(1. / 60., Controls::default());
        }
        assert_eq!(k.effect, None);
    }

    #[test]
    fn umbrella_prevents_rock_and_off_road_penalties_on_a_narrow_bridge() {
        for protected in [false, true] {
            let mut k = Kart::new(20);
            let rock = k
                .track
                .marks
                .iter()
                .find(|m| m.object == Object::Rock && k.track.profile(m.at).1 < 0.8)
                .unwrap();
            k.distance = rock.at - 0.01;
            k.x = rock.x * k.track.profile(rock.at).1;
            k.speed = 27.;
            k.boost = 1.;
            k.held = protected.then_some(Item::Umbrella);
            k.step(
                1. / 60.,
                Controls {
                    use_item: true,
                    ..Default::default()
                },
            );
            assert_eq!(k.impact > 0., !protected);
            assert_eq!(k.speed > 27. && k.boost > 0., protected);
            k.x = 0.8;
            k.speed = 27.;
            assert!(k.grass());
            k.step(1. / 60., Controls::default());
            assert_eq!(k.speed >= 27., protected);
        }
    }

    #[test]
    fn flame_accelerates_through_a_bend_without_pushing_the_car_out() {
        let mut k = Kart::new(1);
        k.held = Some(Item::Flame);
        k.distance = 40.;
        k.speed = 27.;
        assert!(k.turn(k.distance) > 0.9);
        k.step(
            1. / 60.,
            Controls {
                use_item: true,
                ..Default::default()
            },
        );
        assert!(k.speed > 27.);
        assert_eq!(k.x, 0.);
        assert_eq!(k.charge, 100.);
    }

    #[test]
    fn pad_triggers_once_in_its_own_lane() {
        for x in [0., 0.6] {
            let mut k = Kart::new(1);
            k.x = x;
            let first = k.track.marks[0].at;
            k.distance = first - 0.01;
            k.speed = 27.;
            k.step(1. / 60., Controls::default());
            assert_eq!(k.boost > 0., x == 0.);
            let remaining = k.boost;
            k.step(1. / 60., Controls::default());
            assert!(k.boost <= remaining);
        }
    }
}
