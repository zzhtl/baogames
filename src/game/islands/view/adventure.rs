use super::{CORAL, CREAM, Draw, HONEY, MINT, NAVY, StoryArt, brawl, dive, glide, mine};
use crate::game::model::GameSession;
use bevy::prelude::*;

impl Draw<'_> {
    pub(super) fn brawl(&mut self, game: &brawl::Brawl, frame: u32) {
        self.stats(&format!(
            "擂台赛     剩余 {} 秒",
            (brawl::LIMIT - frame).div_ceil(60)
        ));
        for &(x, y, half) in &game.platforms {
            let depth = if half > 100. { 54. } else { 27. };
            self.panel(
                Vec2::new(x, y - depth / 2.),
                Vec2::new(2. * half, depth),
                NAVY,
                0.,
            );
            (self.sprite)(
                StoryArt::picture(
                    &self.art.collection.cliff,
                    Vec2::new(2. * half - 6., depth - 5.),
                ),
                Vec2::new(x, y - depth / 2.),
                0.2,
                0.,
            );
            self.panel(Vec2::new(x, y), Vec2::new(2. * half, 7.), HONEY, 0.3);
            for side in [-1., 1.] {
                self.disc(
                    Vec2::new(x + side * (half - 7.), y - 1.),
                    Vec2::splat(12.),
                    CREAM,
                    0.5,
                );
            }
        }
        for (i, f) in game.fighters.iter().enumerate() {
            let (color, name, x) = if i == 0 {
                (MINT, "松鼠", -187.)
            } else {
                (CORAL, "雪狼", 187.)
            };
            let badge = Vec2::new(x, 185.);
            self.panel(badge, Vec2::new(288., 42.), NAVY.with_alpha(0.91), 14.);
            (self.text)(
                &format!("{name}   × {}     击飞值 {}%", f.lives, f.damage),
                badge,
                17.,
                color,
            );
            let fist = (12..=20).contains(&f.fist);
            let mut sprite = self
                .art
                .collection
                .explorer_art(i * 2 + usize::from(fist), 83.);
            sprite.flip_x = f.face < 0.;
            let at = f.pos + Vec2::Y * (40. + (self.t * 10.).sin() * 1.4);
            let mut tilt = 0.;
            if f.stunned > 0 {
                tilt = 0.36 * f.face;
                self.token(4, at + Vec2::Y * 42., 25.);
            } else if f.fist > 20 {
                tilt = 0.18 * f.face;
                sprite.color = Color::srgb(1., 0.72, 0.59);
                self.disc(
                    at + Vec2::new(f.face * 19., 2.),
                    Vec2::splat(58.),
                    HONEY.with_alpha(0.73),
                    1.,
                );
            }
            self.disc(f.pos, Vec2::new(60., 11.), color, 1.);
            (self.sprite)(sprite, at, 3. + i as f32, tilt);
        }
        if game.reset > 0 {
            self.panel(Vec2::Y * 57., Vec2::new(240., 50.), NAVY, 10.);
            (self.text)("下一回合", Vec2::Y * 57., 23., HONEY);
        }
        self.guide(
            "击飞值越高，下一拳打得越远",
            &format!(
                "{} 出拳    {} 二段跳    下键落台",
                self.primary, self.secondary
            ),
        );
    }

    pub(super) fn dive(&mut self, d: &dive::Dive) {
        let atlas = &self.art.collection;
        let bob = (self.t * 3.).sin() * 3.;
        self.stats(&format!(
            "宝箱  {} / {}     氧气  {} 秒",
            d.total - d.chests.len(),
            d.total,
            d.air.div_ceil(60)
        ));
        let fraction = d.air as f32 / dive::AIR as f32;
        self.meter(
            Vec2::new(34., 211.),
            280.,
            fraction,
            if fraction > 0.25 { MINT } else { CORAL },
        );
        if d.chests.is_empty() {
            self.disc(
                dive::DOCK,
                Vec2::splat(92. + bob),
                HONEY.with_alpha(0.65),
                -1.,
            );
        }
        (self.sprite)(
            atlas.token(20, 83.),
            dive::DOCK + Vec2::Y * bob,
            2.,
            0.05 * bob,
        );
        for &p in &d.chests {
            self.shadow(p - Vec2::Y * 20., 76.);
            (self.sprite)(atlas.explorer_art(5, 72.), p, 2., 0.);
            self.token(4, p + Vec2::new(23., 24. + bob), 16.);
        }
        for &p in &d.bubbles {
            (self.sprite)(atlas.explorer_art(7, 43.), p + Vec2::Y * bob, 2., 0.);
        }
        if let Some(p) = d.pearl {
            (self.sprite)(atlas.explorer_art(15, 48.), p, 2., 0.);
        }
        for j in &d.jellies {
            let mut jelly = atlas.explorer_art(6, 59. + bob);
            if j.asleep > 0 {
                jelly.color = Color::WHITE.with_alpha(0.33);
            }
            (self.sprite)(jelly, j.pos, 3., 0.06 * bob);
        }
        if d.pulse > dive::PULSE - 32 {
            let f = (dive::PULSE - d.pulse) as f32 / 32.;
            (self.sprite)(
                atlas.form(
                    4,
                    Vec2::splat(44. + f * 279.),
                    MINT.with_alpha(0.72 * (1. - f)),
                ),
                d.pos,
                4.,
                0.,
            );
        }
        let mut sub = atlas.explorer_art(4, 76.);
        sub.flip_x = d.facing_left;
        if d.hurt % 10 >= 5 {
            sub.color = CORAL.with_alpha(0.7);
        }
        (self.sprite)(sub, d.pos, 5., bob * 0.025);
        let hint = if d.chests.is_empty() {
            "回到水面的帆船！"
        } else if d.hurt > 40 {
            "水母刺伤！氧气减少"
        } else if fraction < 0.25 {
            "氧气不足，寻找蓝气泡"
        } else {
            "靠近宝箱收集，蓝气泡补氧"
        };
        let sonar = if d.pulse > 0 {
            format!("声波 {:.1} 秒", d.pulse as f32 / 60.)
        } else {
            format!("{} 发声波", self.secondary)
        };
        self.guide(hint, &format!("按住 {} 加速    {sonar}", self.primary));
    }

    pub(super) fn glide(&mut self, g: &glide::Glide, s: &GameSession) {
        use glide::{LANDING, PILOT_X};
        let atlas = &self.art.collection;
        self.stats(&format!(
            "金环 {} / {}   体力 {}   {:.0}%",
            g.passed,
            g.target,
            s.lives,
            100. * (g.distance / g.finish).min(1.)
        ));
        for i in 0..4 {
            let x = (i as f32 * 287. - g.distance * 0.24).rem_euclid(1148.) - 574.;
            let y = if i % 2 == 0 { 146. } else { -158. };
            let mut sprite =
                atlas.explorer_art(if i == 0 { 14 } else { 10 }, if i == 0 { 99. } else { 47. });
            sprite.color = Color::WHITE.with_alpha(0.65);
            (self.sprite)(sprite, Vec2::new(x, y), -3., 0.);
        }
        for gate in &g.gates {
            let x = PILOT_X + gate.at - g.distance;
            if !(-544.0..=544.).contains(&x) {
                continue;
            }
            let mut hoop = atlas.racer(7, 123.);
            if gate.at < g.distance {
                hoop.color = Color::WHITE.with_alpha(0.45);
            }
            (self.sprite)(hoop, Vec2::new(x, gate.y), 1., 0.);
            (self.sprite)(
                atlas.explorer_art(if gate.storm { 13 } else { 11 }, 86.),
                Vec2::new(x, gate.cloud_y()),
                1.,
                0.,
            );
        }
        let flag = PILOT_X + g.finish - g.distance;
        if flag < 544. {
            self.panel(
                Vec2::new(flag, LANDING),
                Vec2::new(116., 112.),
                MINT.with_alpha(0.72),
                2.,
            );
            (self.sprite)(atlas.racer(8, 96.), Vec2::new(flag, LANDING), 3., 0.);
        }
        let pos = Vec2::new(PILOT_X, g.y);
        if g.dash > 96 || g.lift > 0 {
            for j in 1..=3 {
                self.token(
                    4,
                    pos + Vec2::new(-35. - j as f32 * 19., (self.t * 14. + j as f32).sin() * 12.),
                    29. - j as f32 * 6.,
                );
            }
        }
        let mut pilot = atlas.explorer_art(if g.vy > 1. { 9 } else { 8 }, 102.);
        if g.hurt > 0 {
            pilot.color = CORAL;
        }
        (self.sprite)(pilot, pos, 5., g.vy * 0.038);
        let tip = if flag < 430. {
            "对准终点旗的绿色降落区"
        } else if g.hurt > 0 {
            "撞到雷云，损失一点体力"
        } else if g.dash > 96 {
            "冲刺中，可以穿过雷云！"
        } else if g.lift > 0 {
            "上升气流！"
        } else {
            "穿金环，借白云升高，躲雷云"
        };
        self.guide(
            tip,
            &format!(
                "按住 {} 爬升   松开下降   {} 冲刺",
                self.primary, self.secondary
            ),
        );
        self.meter(
            Vec2::new(PILOT_X, g.y - 45.),
            72.,
            1. - g.dash as f32 / 128.,
            MINT,
        );
    }

    pub(super) fn mine(&mut self, g: &mine::Mine, s: &GameSession) {
        use mine::{CART_X, RAIL_Y};
        let atlas = &self.art.collection;
        self.stats(&format!(
            "宝石 {}    体力 {}     {:.0}%",
            g.gems,
            s.lives,
            100. * (g.distance / g.finish).min(1.)
        ));
        let offset = CART_X - g.distance;
        for i in 0..5 {
            let x = (i as f32 * 244. - g.distance * 0.42).rem_euclid(1220.) - 610.;
            let y = 126. + 23. * (i as f32).sin();
            (self.sprite)(
                Sprite::from_color(NAVY, Vec2::new(4., 184.)),
                Vec2::new(x, y + 92.),
                -3.,
                0.,
            );
            self.disc(
                Vec2::new(x, y),
                Vec2::splat(105.),
                HONEY.with_alpha(0.15),
                -2.,
            );
            (self.sprite)(
                atlas.token(22, 64.),
                Vec2::new(x, y),
                -1.,
                0.09 * (self.t * 3.).sin(),
            );
        }
        for i in 0..17 {
            let x = (i as f32 * 64. + offset).rem_euclid(1088.) - 544.;
            if g.obstacles
                .iter()
                .any(|o| o.gap && (x - offset - o.x).abs() < g.half_gap)
            {
                continue;
            }
            for side in [-1., 1.] {
                (self.sprite)(
                    Sprite::from_color(Color::srgb(0.43, 0.22, 0.14), Vec2::new(15., 195.)),
                    Vec2::new(x, RAIL_Y - 92.),
                    0.,
                    side * 0.35,
                );
            }
        }
        let mut start = -490.;
        for o in &g.obstacles {
            let x = offset + o.x;
            if !(-570.0..570.).contains(&x) {
                continue;
            }
            if o.gap {
                self.rail(start, x - g.half_gap);
                start = x + g.half_gap;
                for side in [-1., 1.] {
                    self.disc(
                        Vec2::new(x + side * g.half_gap, RAIL_Y - 8.),
                        Vec2::splat(15.),
                        CORAL,
                        2.,
                    );
                }
            } else if !o.cleared {
                (self.sprite)(atlas.mine(3, 113.), Vec2::new(x, RAIL_Y + 43.), 2., 0.);
            }
            if o.gem {
                let y = RAIL_Y + if o.gap { 168. } else { 112. };
                (self.sprite)(
                    atlas.mine(2, 48.),
                    Vec2::new(x, y + 3. * (self.t * 5.).sin()),
                    2.,
                    0.1,
                );
            }
        }
        self.rail(start, 490.);
        if offset + g.finish < 550. {
            (self.sprite)(
                atlas.racer(8, 129.),
                Vec2::new(offset + g.finish, RAIL_Y + 62.),
                2.,
                0.,
            );
        }
        let drill = g.drilling();
        let mut cart = atlas.mine(usize::from(drill), 102.);
        if drill {
            cart.custom_size = Some(Vec2::new(122., 102.));
        }
        if g.hurt > 0 {
            cart.color = CORAL.with_alpha(0.75);
        }
        (self.sprite)(
            cart,
            Vec2::new(
                CART_X + if drill { 15. } else { 0. },
                RAIL_Y + 44. + g.height(),
            ),
            5.,
            if g.jump > 0 {
                (g.jump as f32 - 24.) * 0.009
            } else {
                0.
            },
        );
        let next = g.obstacles.iter().find(|o| !o.cleared);
        let hint = if g.hurt > 0 {
            "矿车受损，继续前进！"
        } else if let Some(o) = next {
            let t = (o.x - g.distance) / g.speed;
            if o.gap {
                if t <= 29. {
                    "现在跳！"
                } else {
                    "前方断轨，准备跳跃"
                }
            } else if t <= 29. {
                "开钻头，撞碎矿墙！"
            } else {
                "前方矿墙，准备开钻"
            }
        } else {
            "冲过终点旗！"
        };
        self.guide(
            hint,
            &format!("{} 跳跃     {} 钻头", self.primary, self.secondary),
        );
        self.meter(
            Vec2::new(CART_X, RAIL_Y - 38.),
            98.,
            1. - g.drill as f32 / 46.,
            HONEY,
        );
    }

    fn rail(&mut self, left: f32, right: f32) {
        if right <= left {
            return;
        }
        for (y, h, color) in [
            (-12., 23., NAVY),
            (-10., 11., Color::srgb(0.64, 0.42, 0.24)),
            (0., 6., CREAM),
        ] {
            (self.sprite)(
                Sprite::from_color(color, Vec2::new(right - left, h)),
                Vec2::new((left + right) * 0.5, mine::RAIL_Y + y),
                1. + y * 0.01,
                0.,
            );
        }
    }
}
