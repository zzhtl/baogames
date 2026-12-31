use super::{CORAL, CREAM, Draw, FIRE, HONEY, ICE, MINT, NAVY, StoryArt, brawl, dive, glide, mine};
use crate::game::model::GameSession;
use bevy::prelude::*;

impl Draw<'_> {
    pub(super) fn brawl(&mut self, game: &brawl::Brawl, frame: u32) {
        self.stats(&format!(
            "擂台赛     剩余 {} 秒",
            (brawl::LIMIT - frame).div_ceil(60)
        ));
        self.sky(self.t * 46.);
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
            if i == 1 && game.guarding() {
                self.glow(at, 132., HONEY, 1.);
                self.ring(at, 41., HONEY, 1.1);
            }
            if f.stunned > 0 {
                let direction = f.speed.normalize_or(Vec2::X * -f.face);
                self.jet(at, direction, 123., color);
                for j in 1..=3 {
                    let t = j as f32 * 3.;
                    let past = at - f.speed * t - Vec2::Y * 0.24 * t * t;
                    self.disc(past, Vec2::splat(22. - t), color.with_alpha(0.42), 1.);
                }
            } else if fist {
                self.slash(
                    at,
                    57.,
                    if f.face < 0. {
                        std::f32::consts::PI
                    } else {
                        0.
                    },
                    color,
                );
            } else if f.fist > 20 {
                self.ring(
                    at,
                    45. + (f.fist - 20) as f32,
                    if i == 0 {
                        MINT
                    } else if f.fist <= 30 {
                        ICE
                    } else {
                        FIRE
                    },
                    1.,
                );
            }
            self.disc(f.pos, Vec2::new(60., 11.), color, 1.);
            (self.sprite)(sprite, at, 3. + i as f32, tilt);
        }
        if game.impact > 0 {
            let (radius, length, color) = if game.finisher {
                (121., 23., ICE)
            } else {
                (68., 14., HONEY)
            };
            self.burst(
                game.contact,
                radius,
                1. - game.impact as f32 / length,
                color,
            );
        }
        for i in 0..3 {
            let at = Vec2::new(-211. + i as f32 * 24., 151.);
            if i < game.combo {
                self.token(4, at, 23.);
            } else {
                self.disc(at, Vec2::splat(16.), NAVY, 1.);
            }
        }
        if game.reset > 0 {
            self.panel(Vec2::Y * 57., Vec2::new(240., 50.), NAVY, 10.);
            (self.text)("下一回合", Vec2::Y * 57., 23., HONEY);
        }
        let player = game.fighters[0];
        let off = player.pos.x.abs() > game.platforms[0].2;
        if off && game.reset == 0 {
            let x = player.pos.x.signum() * (game.platforms[0].2 - 22.);
            self.ring(Vec2::new(x, game.platforms[0].1), 23., MINT, 2.);
        }
        self.guide(
            if off && player.jumps < 2 {
                if player.pos.x < 0. {
                    "往右跳，回到绿色标记！"
                } else {
                    "往左跳，回到绿色标记！"
                }
            } else if game.finisher && game.impact > 0 {
                "终结拳！击飞对手"
            } else if (21..=30).contains(&game.fighters[1].fist) {
                "蓝圈！贴身起跳反击！"
            } else if game.guarding() {
                "金甲护体！用空中拳或反击"
            } else if game.combo == 2 {
                "二连击！再中一拳就能击飞"
            } else {
                "连中三拳重击，蓝圈起跳反击"
            },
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
        for i in 0..6 {
            let x = i as f32 * 182. - 395. + 25. * (self.t * 0.52 + i as f32).sin();
            self.line(
                Vec2::new(x, 370.),
                Vec2::new(x - 194., -281.),
                124.,
                CREAM.with_alpha(0.27),
                -5.,
            );
        }
        for i in 0..18 {
            let t = (i as f32 * 0.47 + self.t * (0.13 + (i % 4) as f32 * 0.018)).fract();
            let x = (i as f32 * 147.).rem_euclid(960.) - 480. + 8. * (self.t + i as f32).sin();
            self.ring(
                Vec2::new(x, 422. * t - 211.),
                3. + t * 6.,
                ICE.with_alpha(0.45),
                -3.,
            );
        }
        self.meter(
            Vec2::new(34., 211.),
            280.,
            fraction,
            if fraction > 0.25 { MINT } else { CORAL },
        );
        if let Some((x, tide)) = d.current {
            self.panel(Vec2::X * x, Vec2::new(96., 366.), ICE.with_alpha(0.13), -3.);
            for i in 0..15 {
                let dx = (i as f32 * 1.76).sin() * 35.;
                let y = (i as f32 * 71. - (self.t * 1.32).cos() * 97.).rem_euclid(355.) - 177.;
                let at = Vec2::new(x + dx, y);
                self.line(at, at - Vec2::Y * tide * 31., 9., ICE, -2.);
                self.ring(at, 3. + (i % 3) as f32, CREAM.with_alpha(0.7), -1.);
            }
        }
        if d.chests.is_empty() {
            let direction = dive::DOCK - d.pos;
            let count = (direction.length() / 32.) as usize;
            for i in 1..count {
                let f = (i as f32 + (self.t * 1.7).fract()) / count as f32;
                self.disc(d.pos + direction * f, Vec2::splat(7.), HONEY, 1.);
            }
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
        for chest in &d.chests {
            let p = chest.pos;
            self.shadow(p - Vec2::Y * 20., 76.);
            (self.sprite)(atlas.explorer_art(5, 72.), p, 2., 0.);
            if chest.locked {
                let in_range = d.pos.distance(p) < 143.;
                self.ring(p, 35. + bob, if in_range { MINT } else { HONEY }, 2.2);
                let badge = p + Vec2::new(24., 23.);
                self.disc(badge, Vec2::splat(31.), NAVY, 3.);
                (self.text)("锁", badge, 15., HONEY);
            } else {
                self.spark(p + Vec2::new(23., 24. + bob), 27., HONEY);
            }
        }
        for &p in &d.bubbles {
            (self.sprite)(atlas.explorer_art(7, 43.), p + Vec2::Y * bob, 2., 0.);
        }
        if let Some(p) = d.pearl {
            (self.sprite)(atlas.explorer_art(15, 48.), p, 2., 0.);
        }
        for j in &d.jellies {
            let mut jelly = atlas.explorer_art(6, 59. + bob);
            if j.asleep == 0 {
                self.glow(j.pos, 121. + bob, Color::srgba(0.98, 0.21, 0.82, 0.8), 1.);
            }
            if j.asleep > 0 {
                jelly.color = Color::WHITE.with_alpha(0.33);
            }
            (self.sprite)(jelly, j.pos, 3., 0.06 * bob);
        }
        if d.ping > 0 {
            let f = 1. - d.ping as f32 / 32.;
            self.ring(d.origin, 143., MINT.with_alpha(1. - f), 4.);
            for j in 0..3 {
                self.ring(
                    d.origin,
                    143. * (f - j as f32 * 0.14).max(0.),
                    ICE.with_alpha(1. - f),
                    4.1,
                );
            }
        }
        let facing = if d.facing_left { -1. } else { 1. };
        self.line(
            d.pos,
            d.pos + Vec2::X * facing * 195.,
            95.,
            CREAM.with_alpha(0.4),
            0.,
        );
        for i in 0..9 {
            let fraction = (self.t * 1.4 + i as f32 * 0.112).fract();
            let pos = d.pos
                + Vec2::new(
                    -facing * (28. + 47. * fraction),
                    fraction * 41. + 6. * (i as f32 * 3.7).sin(),
                );
            self.ring(pos, 7. - 4. * fraction, ICE.with_alpha(1. - fraction), 3.);
        }
        let mut sub = atlas.explorer_art(4, 76.);
        sub.flip_x = d.facing_left;
        if d.hurt % 10 >= 5 {
            sub.color = CORAL.with_alpha(0.7);
        }
        (self.sprite)(sub, d.pos, 5., bob * 0.025);
        if d.pulse > 0 {
            self.meter(
                d.pos + Vec2::Y * if d.pos.y < -150. { 38. } else { -38. },
                54.,
                1. - d.pulse as f32 / dive::PULSE as f32,
                ICE,
            );
        }
        if fraction < 0.25 {
            self.ring(d.pos, 45. + bob, CORAL, 3.);
        }
        let hint = if d.chests.is_empty() && fraction < 0.25 {
            "氧气不足，沿金色航线返航！"
        } else if d.chests.is_empty() {
            "回到水面的帆船！"
        } else if d.hurt > 40 {
            "水母刺伤！氧气减少"
        } else if fraction < 0.25 {
            if d.bubbles.is_empty() {
                "松开加速，节省氧气"
            } else {
                "氧气不足，寻找蓝气泡"
            }
        } else {
            if d.chests.iter().any(|c| c.locked) {
                "靠近金锁，圈变绿时放声波"
            } else {
                "靠近宝箱收集，蓝气泡补氧"
            }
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
        self.sky(g.distance);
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
            let center = Vec2::new(x, gate.height(g.distance));
            let mut hoop = atlas.racer(7, 123.);
            if gate.charged && gate.at >= g.distance {
                hoop.color = CORAL;
                self.glow(center, 183., FIRE, 0.);
                self.ring(center, 58. + 3. * (self.t * 11.).sin(), FIRE, 1.5);
                for j in 0..6 {
                    let dir =
                        Vec2::from_angle(j as f32 * std::f32::consts::FRAC_PI_3 + self.t * 3.);
                    self.spark(center + dir * 50., 32., CREAM);
                }
                let bolt = [
                    Vec2::new(9., 23.),
                    Vec2::new(-7., 2.),
                    Vec2::new(8., 2.),
                    Vec2::new(-6., -21.),
                ];
                for ends in bolt.windows(2) {
                    let d = ends[1] - ends[0];
                    (self.sprite)(
                        Sprite::from_color(CREAM, Vec2::new(d.length() + 3., 5.)),
                        center + ends[0].midpoint(ends[1]),
                        1.6,
                        d.to_angle(),
                    );
                }
            } else if gate.at >= g.distance {
                self.glow(center, 154., HONEY, 0.);
                self.spark(center, 27., Color::WHITE);
            }
            if gate.at < g.distance {
                hoop.color = Color::WHITE.with_alpha(0.45);
            }
            (self.sprite)(hoop, center, 1., 0.);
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
        let sprint = g.dash > 96;
        let forward = Vec2::from_angle(g.vy * 0.066);
        if g.flash > 0 {
            self.burst(
                pos - Vec2::X * (24 - g.flash) as f32 * 3.,
                91.,
                1. - g.flash as f32 / 24.,
                HONEY,
            );
        }
        self.jet(
            pos - forward * 20.,
            forward,
            if sprint { 222. } else { 109. },
            if sprint { ICE } else { CREAM },
        );
        if sprint || g.lift > 0 {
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
        if g.streak >= 2 && g.y < 113. {
            let tag = Vec2::new(-260., 189.);
            self.panel(tag, Vec2::new(130., 32.), NAVY, 14.);
            (self.text)(&format!("连穿 × {}", g.streak), tag, 18., HONEY);
        }
        let tip = if flag < 430. {
            "对准终点旗的绿色降落区"
        } else if g.hurt > 0 {
            "触电，损失一点体力"
        } else if g.flash > 0 && g.centered {
            "正中环心！额外加 80 分"
        } else if g
            .gates
            .iter()
            .find(|r| r.at > g.distance)
            .is_some_and(|r| r.charged)
        {
            "红色电环！冲刺穿过能再冲刺"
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
            Vec2::new(PILOT_X, g.y + if g.y < -150. { 47. } else { -45. }),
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
        self.motes(HONEY);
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
            let flicker = (self.t * 5. + i as f32 * 1.2).sin();
            self.glow(
                Vec2::new(x, y),
                242. + 27. * flicker,
                HONEY.with_alpha(0.72 + 0.17 * flicker),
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
                self.glow(Vec2::new(x, RAIL_Y - 54.), 239., FIRE, -1.);
                for i in 0..7 {
                    let phase = (i as f32 * 0.146 + self.t * 0.95).fract();
                    let dx = (i as f32 * 8.).cos() * g.half_gap;
                    self.spark(
                        Vec2::new(x + dx, RAIL_Y - 110. + phase * 180.),
                        17. * (1. - phase),
                        HONEY,
                    );
                }
                if o.wall && !o.cleared {
                    let rock = Vec2::new(x, RAIL_Y + 159.);
                    self.ring(rock, 48., FIRE, 1.);
                    (self.sprite)(atlas.mine(3, 97.), rock, 2., 0.);
                }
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
                if !o.gap {
                    let gold = Vec2::new(x, RAIL_Y + 188.);
                    self.ring(gold, 27., HONEY, 1.);
                    self.glow(gold, 94., HONEY, 1.);
                    self.token(4, gold, 40.);
                }
                let y = RAIL_Y
                    + if o.gap && o.wall {
                        222.
                    } else if o.gap {
                        168.
                    } else {
                        112.
                    };
                self.glow(Vec2::new(x, y), 108., ICE, 1.);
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
        let at = Vec2::new(CART_X, RAIL_Y + 44. + g.height());
        self.jet(
            at - Vec2::X * 35.,
            Vec2::X,
            if drill { 159. } else { 80. },
            HONEY,
        );
        for i in 0..3 {
            let slot = Vec2::new(CART_X - 24. + i as f32 * 24., RAIL_Y - 60.);
            if i < g.chain {
                (self.sprite)(atlas.mine(2, 23.), slot, 3., 0.);
            } else {
                self.ring(slot, 7., ICE, 3.);
            }
        }
        if g.shield {
            self.glow(at, 196., ICE, 3.);
            self.ring(at, 61., ICE, 6.);
        }
        if g.smash > 0 {
            let t = 1. - g.smash as f32 / 20.;
            for i in 0..8 {
                let v = Vec2::new((i as f32 * 2.5).cos() * 94., 65. + i as f32 * 21.);
                let p = at + Vec2::X * 52. + v * t - Vec2::Y * 190. * t * t;
                (self.sprite)(atlas.mine(3, 23. * (1. - t)), p, 4., t * 8.);
            }
            self.burst(at + Vec2::X * 43., 98., 1. - g.smash as f32 / 20., HONEY);
        }
        let mut cart = atlas.mine(usize::from(drill), 102.);
        if drill {
            self.slash(at + Vec2::X * 37., 37., (self.t * 38.).sin(), ICE);
            cart.custom_size = Some(Vec2::new(122., 102.));
        }
        if g.landed > 0 && g.jump == 0 {
            let t = (1. - g.landed as f32 / 8.) * std::f32::consts::PI;
            let squash = 0.09 * t.sin();
            cart.custom_size = Some(Vec2::new(102. * (1. + squash), 102. * (1. - squash)));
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
            "撞击！留意下一处障碍"
        } else if g.pickup > 0 {
            "高空金晶！双倍宝石分"
        } else if g.smash > 0 {
            if g.shield {
                "破岩成功！护罩已展开"
            } else {
                "破岩成功！"
            }
        } else if let Some(o) = next {
            let t = (o.x - g.distance) / g.speed;
            if o.gap && o.wall {
                if g.jump > 0 {
                    "空中开钻，击碎悬石！"
                } else {
                    "悬石断轨，先跳再开钻！"
                }
            } else if o.gap {
                if g.jump > 0 {
                    "越过断轨，准备落地"
                } else if t <= 29. {
                    "现在跳！"
                } else {
                    "前方断轨，准备跳跃"
                }
            } else if t <= 29. {
                "开钻头，撞碎矿墙！"
            } else {
                "平钻取宝石，跳起再钻取金晶"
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
