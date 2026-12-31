//! 飞翼拉力赛，跳台和金环的相对位置用里程表示，与帧率、加速状态无关。
use super::track::{Item, Object, Track};
use super::{Controls, approach, tick_effect};
use crate::common::audio::SfxKind;

pub(super) const ROLL_DISTANCE: f32 = 28.;

pub(super) struct Rally {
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
    pub drift: f32,
    pub wings: f32,
    pub hop: f32,
    pub rings: u32,
    pub draft: f32,
    pub roll: Option<f32>,
    pub tricks: u32,
    pub failed_roll: bool,
    pub landed: f32,
    pub overtake: f32,
    pub rivals: [f32; 3],
}

impl Rally {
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
            drift: 0.,
            wings: 0.,
            hop: 0.,
            rings: 0,
            draft: 0.,
            roll: None,
            tricks: 0,
            failed_roll: false,
            landed: 0.,
            overtake: 0.,
            rivals: [10., 21., 33.],
        }
    }

    pub fn finish(&self) -> f32 {
        self.track.length
    }

    pub fn target(&self) -> usize {
        match self.level {
            1..=4 => 3,
            5..=10 => 2,
            _ => 1,
        }
    }

    pub fn target_label(&self) -> &'static str {
        ["第一名", "前两名", "前三名"][self.target() - 1]
    }

    pub fn rank(&self) -> usize {
        1 + self.rivals.iter().filter(|&&at| at > self.distance).count()
    }

    pub fn score(&self) -> u32 {
        (4 - self.rank() as u32) * 500
            + self.rings * 120
            + self.tricks * 280
            + (self.finish() * 1.6 - self.time * 32.).max(0.) as u32
    }

    pub fn turn(&self, at: f32) -> f32 {
        self.track.profile(at).0
    }

    pub fn using(&self, item: Item) -> bool {
        self.effect.is_some_and(|(active, _)| active == item)
    }

    pub fn rival_x(&self, i: usize) -> f32 {
        let split = self.track.profile(self.rivals[i]).1;
        let lane = [-0.54, 0.54, 0.][i];
        if split.abs() > 0.02 {
            if i == 0 { -0.61 } else { 0.61 }
        } else {
            lane + 0.12 * (self.time * 1.4 + 2. * i as f32).sin()
        }
    }

    pub fn height(&self) -> f32 {
        let arc = |phase: f32| 4. * phase * (1. - phase);
        110. * arc(self.wings / 94.) + 68. * arc(self.hop / 0.78)
    }

    pub fn rough(&self) -> bool {
        let divider = self.track.profile(self.distance).1;
        self.wings == 0. && (self.x.abs() > 0.98 || self.x.abs() < divider.abs())
    }

    pub fn shortcut(&self) -> bool {
        let split = self.track.profile(self.distance).1;
        split.abs() > 0.1 && self.x * split.signum() > split.abs() && self.x.abs() < 0.98
    }

    pub fn step(&mut self, dt: f32, input: Controls) -> Option<SfxKind> {
        let mut sound = None;
        self.impact = (self.impact - dt).max(0.);
        self.landed = (self.landed - dt).max(0.);
        self.overtake = (self.overtake - dt).max(0.);
        let rank = self.rank();
        self.boost = (self.boost - dt).max(0.);
        self.hop = (self.hop - dt).max(0.);
        tick_effect(&mut self.effect, dt);
        if input.secondary
            && let Some(item) = self.held.take()
        {
            self.effect = Some((
                item,
                match item {
                    Item::Pulse => 2.4,
                    Item::Shield => 4.,
                    Item::Turbo => 2.1,
                },
            ));
            sound = Some(SfxKind::Powerup);
        }
        if input.primary && self.hop == 0. && self.roll.is_none() {
            if self.wings == 0. {
                self.hop = 0.78;
            } else {
                self.roll = Some(0.);
            }
            sound = Some(SfxKind::Jump);
        }
        let turn = self.turn(self.distance);
        let rough = self.rough() && !self.using(Item::Shield);
        self.steer = approach(self.steer, input.steer, 7. * dt);
        if !input.drift {
            if self.drift >= 0.38 {
                self.boost = self.boost.max(0.65 + self.drift);
                sound = Some(SfxKind::Powerup);
            }
            self.drift = 0.;
        } else if rough || self.wings > 0. {
            self.drift = 0.;
        } else if turn * self.steer > 0.09 {
            self.drift = (self.drift + dt).min(1.25);
        }

        // 跟车蓄力，脱离尾流才喷射；刹车、撞车和驶出路面会打断蓄力。
        let drafting = self.rivals.iter().enumerate().any(|(i, at)| {
            (0.0..23.).contains(&(at - self.distance)) && (self.x - self.rival_x(i)).abs() < 0.26
        });
        if rough || input.brake || self.impact > 0. || self.wings > 0. {
            self.draft = 0.;
        } else if drafting {
            self.draft = (self.draft + dt * 1.75).min(1.);
        } else if self.draft >= 1. {
            self.boost = self.boost.max(1.85);
            self.draft = 0.;
            sound = Some(SfxKind::Powerup);
        } else {
            self.draft = (self.draft - dt).max(0.);
        }
        let top = if input.brake {
            13.
        } else if rough {
            12.
        } else if self.using(Item::Turbo) {
            58.
        } else if self.shortcut() {
            53.
        } else if self.boost > 0. {
            50.
        } else if self.wings > 0. {
            42.
        } else {
            33.
        };
        self.speed = approach(self.speed, top, dt * 24.);
        let force = turn * (self.speed / 33.).min(1.2) * (0.88 + self.level as f32 * 0.018);
        let grip = if self.drift > 0. { 2.15 } else { 1.72 };
        self.x = (self.x + (grip * self.steer - force) * dt).clamp(-1.15, 1.15);

        let before = self.distance;
        self.distance = (before + self.speed * dt).min(self.finish());
        let advanced = self.distance - before;
        let elapsed = advanced / self.speed;
        if let Some(progress) = &mut self.roll {
            *progress = (*progress + self.wings.min(advanced) / ROLL_DISTANCE).min(1.);
            if self.wings <= advanced {
                if *progress >= 1. {
                    self.tricks += 1;
                    self.landed = 0.75;
                    self.failed_roll = false;
                    self.boost = self.boost.max(2.25);
                    sound = Some(SfxKind::Powerup);
                } else {
                    self.failed_roll = true;
                    self.impact = 0.65;
                    self.boost = 0.;
                    self.speed *= 0.55;
                    sound = Some(SfxKind::Hit);
                }
                self.roll = None;
            }
        }
        self.wings = (self.wings - advanced).max(0.);
        self.time += elapsed;
        let pulse = if self.using(Item::Pulse) { 0.48 } else { 1. };
        for (i, at) in self.rivals.iter_mut().enumerate() {
            let cruise = 28.5 + 1.35 * i as f32 + 0.29 * self.level as f32;
            let pace = cruise + 1.4 * (self.time * 1.3 + i as f32).sin();
            *at += elapsed * pace.min(6. + 18. * self.time) * pulse;
        }
        if self.rank() < rank {
            self.overtake = 0.8;
        }
        for mark in &self.track.marks {
            if !(before < mark.at && mark.at <= self.distance)
                || (self.x - mark.x).abs() > mark.half_width()
            {
                continue;
            }
            match mark.object {
                Object::Ramp => {
                    self.hop = 0.;
                    self.wings = 94.;
                    sound = Some(SfxKind::Jump);
                }
                Object::Ring if self.wings > 0. => {
                    self.rings += 1;
                    self.boost = 1.6;
                    sound = Some(SfxKind::Coin);
                }
                Object::Pickup(item) if self.held.is_none() => {
                    self.held = Some(item);
                    sound = Some(SfxKind::Match);
                }
                Object::Barrier if self.height() < 27. && !self.using(Item::Shield) => {
                    self.speed *= 0.38;
                    self.boost = 0.;
                    self.drift = 0.;
                    self.impact = 0.6;
                    sound = Some(SfxKind::Hit);
                }
                _ => {}
            }
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 60.;

    #[test]
    fn first_ramp_deploys_wings_both_rings_boost_and_landing_retracts_them() {
        let mut race = Rally::new(1);
        while race.distance < 113. {
            race.step(DT, Controls::default());
        }
        assert_eq!(race.rings, 2);
        assert!(race.boost > 0. && race.height() > 27.);
        assert_eq!(race.impact, 0.);
        assert_eq!(race.held, Some(Item::Pulse));
        while race.distance < 140. {
            race.step(DT, Controls::default());
        }
        assert_eq!(race.height(), 0.);
        assert_eq!(race.rings, 2);
    }

    #[test]
    fn missed_ramp_does_not_award_rings_and_hop_or_shield_clears_a_barrier() {
        for mode in 0..3 {
            let mut race = Rally::new(1);
            race.distance = 78.9;
            race.speed = 33.;
            if mode == 2 {
                race.held = Some(Item::Shield);
            }
            race.step(
                DT,
                Controls {
                    primary: mode == 1,
                    secondary: mode == 2,
                    ..Default::default()
                },
            );
            while race.distance < 92. {
                race.step(DT, Controls::default());
            }
            assert_eq!(race.rings, 0);
            assert_eq!(race.impact > 0., mode == 0);
        }
    }

    #[test]
    fn drift_boosts_on_release_and_fork_has_two_distinct_routes() {
        let mut race = Rally::new(2);
        race.distance = 225.;
        race.x = -0.6;
        assert!(race.shortcut());
        race.x = 0.;
        assert!(race.rough());
        race.x = 0.6;
        assert!(!race.shortcut() && !race.rough());
        race.distance = 370.;
        race.x = -0.45;
        race.speed = 33.;
        for _ in 0..26 {
            race.step(
                DT,
                Controls {
                    steer: 1.,
                    drift: true,
                    ..Default::default()
                },
            );
        }
        assert!(race.drift >= 0.38 && race.boost == 0.);
        race.step(DT, Controls::default());
        assert!(race.boost > 0. && race.drift == 0.);
    }

    #[test]
    fn pulse_slows_every_opponent_and_turbo_pushes_past_cruise_speed() {
        let mut control = Rally::new(1);
        for item in [Item::Pulse, Item::Turbo] {
            let mut race = Rally::new(1);
            race.speed = 33.;
            race.held = Some(item);
            for i in 0..20 {
                race.step(
                    DT,
                    Controls {
                        secondary: i == 0,
                        ..Default::default()
                    },
                );
                control.step(DT, Controls::default());
            }
            assert!(race.held.is_none() && race.using(item));
            match item {
                Item::Pulse => assert!(race.rivals.iter().zip(control.rivals).all(|(a, b)| *a < b)),
                Item::Turbo => assert!(race.speed > 33.),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn a_charged_slipstream_releases_when_leaving_the_lane() {
        let mut race = Rally::new(1);
        race.speed = 33.;
        race.time = 4.;
        race.rivals = [148., 151., 12.];
        for _ in 0..40 {
            race.step(DT, Controls::default());
        }
        assert!(race.draft >= 1.);
        assert_eq!(race.boost, 0.);
        race.x = 0.66;
        race.step(DT, Controls::default());
        assert_eq!(race.draft, 0.);
        assert!(race.boost > 1.);
    }

    #[test]
    fn a_landing_trick_must_be_finished_before_touchdown() {
        for (wings, success) in [(43., true), (28., true), (27.9, false), (6., false)] {
            let mut race = Rally::new(1);
            race.distance = 136. - wings;
            race.speed = 42.;
            race.wings = wings;
            race.x = 0.65;
            race.step(
                DT,
                Controls {
                    primary: true,
                    ..Default::default()
                },
            );
            while race.wings > 0. {
                race.step(DT, Controls::default());
            }
            assert_eq!(race.tricks, u32::from(success));
            assert_eq!(race.impact > 0., !success);
        }
    }

    #[test]
    fn keyboard_routes_win_all_twenty_rallies_but_idle_driving_loses() {
        for level in 1..=20 {
            for active in [false, true] {
                let mut race = Rally::new(level);
                let mut steer = 0.;
                for frame in 0..7200 {
                    let mut input = Controls::default();
                    if active {
                        let (turn, split) = race.track.profile(race.distance + 10.);
                        let upcoming = race
                            .track
                            .marks
                            .iter()
                            .find(|m| m.at > race.distance && m.at < race.distance + 32.);
                        if frame % 10 == 0 {
                            let lane = if split != 0. {
                                split.signum() * 0.62
                            } else {
                                upcoming.map_or(0., |m| match m.object {
                                    Object::Barrier => 0.,
                                    _ => m.x,
                                })
                            };
                            let correction = (lane - race.x) * 4. + turn * 0.62;
                            steer = if correction.abs() > 0.22 {
                                correction.signum()
                            } else {
                                0.
                            };
                        }
                        input.steer = steer;
                        input.drift = turn.abs() > 0.24;
                        input.primary = upcoming.is_some_and(|m| {
                            m.object == Object::Barrier && m.at < race.distance + 12.
                        });
                        input.secondary = race.held.is_some() && race.effect.is_none();
                    }
                    race.step(DT, input);
                    if race.distance >= race.finish() {
                        break;
                    }
                }
                assert_eq!(race.distance, race.finish());
                assert_eq!(
                    race.rank() <= race.target(),
                    active,
                    "第 {level} 关，名次 {}，用时 {}，金环 {}",
                    race.rank(),
                    race.time,
                    race.rings
                );
            }
        }
    }
}
