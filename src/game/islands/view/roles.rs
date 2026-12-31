use super::{
    CORAL, CREAM, Draw, FIRE, GameSession, HONEY, ICE, Light, MINT, NAVY, TileArt, dragon, escort,
    knight, mage, ninja,
};
use bevy::prelude::*;

impl Draw<'_> {
    pub(super) fn escort(&mut self, g: &escort::Escort, s: &GameSession) {
        let atlas = &self.art.collection;
        let bob = (self.t * 3.).sin() * 6.;
        self.sky(self.t * 221.);
        for i in 0..5 {
            let x = (i as f32 * 214. - self.t * 92.).rem_euclid(1070.) - 535.;
            let mut cloud = atlas.token(13, 102.);
            cloud.color = Color::WHITE.with_alpha(0.45);
            (self.sprite)(cloud, Vec2::new(x, 160. * (i as f32 * 2.).cos()), -4., 0.);
        }
        self.jet(g.pos - Vec2::X * 25., Vec2::X, 95., ICE);
        if g.shield > 255 {
            self.ring(g.pos, 55., ICE, 4.1);
            let barrier = Vec2::new(-278., 0.);
            for (shape, size, tint) in [
                (Light::Glow, Vec2::new(304., 553.), ICE.with_alpha(0.68)),
                (Light::Ring, Vec2::new(227., 484.), MINT.with_alpha(0.68)),
                (Light::Arc, Vec2::new(232., 494.), ICE),
            ] {
                (self.sprite)(atlas.light(shape, size, tint), barrier, 0., 0.);
            }
            for i in 0..8 {
                let angle = self.t * 2. + i as f32 * std::f32::consts::FRAC_PI_4;
                self.spark(
                    barrier + Vec2::from_angle(angle) * Vec2::new(92., 196.),
                    19.,
                    CREAM,
                );
            }
            if g.shield > 342 {
                self.slash(g.pos, 56., 0., ICE);
            }
            self.glow(g.pos, 165., MINT, 0.);
        }
        (self.sprite)(atlas.role(1, 123.), Vec2::new(-278., bob), 1., 0.);
        let mut ship = atlas.role(0, 76.);
        if g.hurt > 0 && g.hurt % 10 < 5 {
            ship.color = CORAL;
        }
        (self.sprite)(ship, g.pos, 4., g.bank + bob * 0.007);
        if g.shield > 0 {
            let (f, tint) = if g.shield > 342 {
                ((g.shield - 342) as f32 / 23., HONEY)
            } else if g.shield > 255 {
                ((g.shield - 255) as f32 / 87., ICE)
            } else {
                (1. - g.shield as f32 / 255., MINT)
            };
            self.meter(
                g.pos + Vec2::Y * if g.pos.y < -145. { 49. } else { -49. },
                63.,
                f,
                tint,
            );
        }
        for &shot in &g.shots {
            self.line(shot - Vec2::X * 42., shot + Vec2::X * 25., 32., FIRE, 2.9);
            self.disc(shot, Vec2::new(26., 10.), HONEY, 3.);
            self.disc(shot, Vec2::new(15., 5.), CREAM, 3.2);
        }
        for d in &g.drones {
            (self.sprite)(atlas.role(2, 53.), d.pos, 2., bob * 0.02);
            if d.hp >= 2 {
                self.meter(d.pos + Vec2::Y * 28., 36., 1., CORAL);
            }
        }
        if g.left == 0 {
            let rage = g.hp <= g.max_hp / 2;
            self.glow(g.boss, 197., if rage { FIRE } else { HONEY }, 0.);
            if g.volley <= 36 {
                self.line(g.boss, g.aim, 14., CORAL, 1.);
                self.ring(g.aim, 19. + g.volley as f32, FIRE, 4.1);
                self.spark(g.boss - Vec2::X * 43., 88. - g.volley as f32, CREAM);
            }
            (self.sprite)(atlas.role(3, 133.), g.boss, 2., 0.);
            self.meter(
                g.boss + Vec2::Y * 69.,
                125.,
                g.hp as f32 / g.max_hp as f32,
                CORAL,
            );
        }
        for &(p, velocity) in &g.stingers {
            if g.shield == 0 && velocity.dot(g.pos - p) > 0. && g.pos.distance(p) < 123. {
                self.ring(p, 17., CREAM, 3.);
            }
            self.line(p - velocity * 16., p + velocity * 3., 28., FIRE, 3.1);
            self.disc(p, Vec2::splat(19.), FIRE, 3.2);
            self.spark(p, 23., CREAM);
        }
        if let Some((p, t)) = g.impact {
            self.burst(p, 48., 1. - t as f32 / 14., HONEY);
        }
        if g.reflect > 0 {
            let target = g.boss - Vec2::X * 28.;
            for (size, color) in [(85., ICE), (22., CREAM)] {
                self.line(g.pos, target, size * g.reflect as f32 / 22., color, 4.2);
            }
            self.burst(target, 108., 1. - g.reflect as f32 / 22., ICE);
        }
        if g.chain >= 2 && g.impact.is_some() {
            let at = Vec2::new(-254., 194.);
            self.panel(at, Vec2::new(150., 30.), NAVY, 14.);
            (self.text)(&format!("连续击落 × {}", g.chain), at, 16., HONEY);
        }
        self.stats(&format!("护航体力 {}    {} 分", s.lives, s.score));
        let shield = if g.shield > 342 {
            "精准反弹中".into()
        } else if g.shield > 255 {
            "屏障保护中".into()
        } else if g.shield == 0 {
            format!("{} 护盾", self.secondary)
        } else {
            format!("屏障 {:.1} 秒", g.shield as f32 / 60.)
        };
        self.guide(
            if g.reflect > 0 {
                "完美反射！蜂后受到重创"
            } else if g.left == 0 && g.volley <= 36 {
                "已被锁定，离开红圈！"
            } else if g.left == 0 {
                "蜂刺靠近时开盾反弹！"
            } else {
                "击落机械蜂可加快护盾恢复"
            },
            &format!("按住 {} 射击    {shield}", self.primary),
        );
    }

    pub(super) fn ninja(&mut self, g: &ninja::Ninja, s: &GameSession) {
        use ninja::{EXIT, STEP, center};
        let atlas = &self.art.collection;
        self.stats(&format!(
            "体力 {}  隐身 {}  剩 {} 步",
            s.lives,
            g.smoke,
            g.limit - g.turn
        ));
        self.motes(ICE);
        for x in 0..9 {
            for y in 0..5 {
                let p = IVec2::new(x, y);
                let at = center(p);
                let lit = g.lit(p);
                let color = if p == g.pos {
                    if g.cloak { MINT } else { HONEY }
                } else if lit {
                    Color::srgba(0.97, 0.25, 0.22, 0.80)
                } else {
                    Color::srgba(0.56, 0.78, 1., 0.19)
                };
                (self.sprite)(
                    Sprite::from_color(color, Vec2::splat(STEP - 3.)),
                    at,
                    -1.,
                    0.,
                );
                if lit {
                    self.glow(at, 86., FIRE, 0.);
                    self.spark(at, 20., CREAM);
                }
                if g.lit_at(p, g.turn + 1) {
                    self.line(
                        at + Vec2::new(-35., -26.),
                        at + Vec2::new(35., -26.),
                        18.,
                        HONEY,
                        4.2,
                    );
                }
            }
        }
        for (i, &p) in g.guards.iter().enumerate() {
            let dir = ninja::Ninja::facing(i, g.turn).as_vec2();
            let end = (p + dir.as_ivec2() * 3).clamp(IVec2::ZERO, EXIT);
            self.line(center(p), center(end), 31., CORAL, 0.2);
            let next = ninja::Ninja::facing(i, g.turn + 1).as_vec2();
            let pass = g.trail.map_or(0., |(_, ticks)| ticks as f32 / 12.);
            if pass > 0. {
                let old = ninja::Ninja::facing(i, g.turn + 3).as_vec2();
                self.line(
                    center(p),
                    center(p) + old.lerp(dir, 1. - pass) * 148.,
                    29.,
                    CORAL.with_alpha(pass * 0.52),
                    0.3,
                );
            }
            let mut guard = atlas.role(5, 58.);
            guard.flip_x = dir.x < 0.;
            (self.sprite)(guard, center(p), 1., 0.);
            (self.sprite)(
                atlas.form(5, Vec2::splat(17.), HONEY),
                center(p) + next * 26.,
                2.,
                next.to_angle() - std::f32::consts::FRAC_PI_2,
            );
        }
        for &p in &g.bushes {
            (self.sprite)(atlas.role(7, 59.), center(p), 1., 0.);
        }
        if let Some(key) = g.key {
            let at = center(key);
            self.glow(at, 102., HONEY, 0.);
            (self.sprite)(
                self.art.tile(TileArt::Key, 51.),
                at,
                2.,
                0.14 * (self.t * 4.).sin(),
            );
        }
        let gate = if g.carrying && g.key.is_none() {
            TileArt::OpenGate
        } else {
            TileArt::ClosedGate
        };
        (self.sprite)(self.art.tile(gate, 67.), center(EXIT), 1., 0.);
        if !g.carrying {
            (self.sprite)(atlas.role(6, 57.), center(g.scroll), 2., 0.);
        }
        if let Some((p, ticks)) = g.trail {
            let fade = ticks as f32 / 12.;
            let mut shadow = atlas.role(4, 58.);
            shadow.color = ICE.with_alpha(fade * 0.54);
            (self.sprite)(shadow, center(p), 2., 0.);
            self.line(center(p), center(g.pos), 64., MINT.with_alpha(fade), 2.);
        }
        let mut cat = atlas.role(4, 62.);
        if g.cloak {
            self.ring(center(g.pos), 33., MINT, 3.);
            cat.color = Color::WHITE.with_alpha(0.73);
        }
        let bounce = g
            .trail
            .map_or(0., |(_, t)| (t as f32 * std::f32::consts::PI / 12.).sin());
        (self.sprite)(
            cat,
            center(g.pos) + Vec2::Y * bounce * 5.,
            4.,
            -bounce * 0.1,
        );
        self.guide(
            if g.lit(g.pos) && !g.cloak {
                "灯光照到这里了，快移开！"
            } else {
                g.hint
            },
            &format!("方向移动   {} 等待   {} 隐身", self.primary, self.secondary),
        );
    }

    pub(super) fn knight(&mut self, g: &knight::Knight, s: &GameSession) {
        let atlas = &self.art.collection;
        let giant = s.level >= 6;
        let y = if giant { -125. } else { -144. };
        let gate = if g.left == 0 {
            TileArt::OpenGate
        } else {
            TileArt::ClosedGate
        };
        (self.sprite)(self.art.tile(gate, 121.), Vec2::new(270., y + 51.), 0., 0.);
        self.motes(if giant { HONEY } else { MINT });
        self.shadow(Vec2::new(g.x, y), 143.);
        if g.block != 0 {
            self.meter(Vec2::new(g.x, y - 22.), 76., 1. - g.block as f32 / 46., ICE);
        }
        let stance = if g.block > 23 {
            2
        } else if g.sword > 8 {
            1
        } else {
            0
        };
        let mut hero = atlas.hero(stance, 155.);
        if g.hurt > 0 {
            hero.color = CORAL;
        }
        let recoil = (g.hurt as f32 / 25.).powi(2);
        let chest = Vec2::new(g.x, y + 65. + (self.t * 3.8).sin() * 1.8 + recoil * 9.);
        if g.block > 23 {
            self.glow(chest, 218., ICE, 1.);
            self.slash(chest, 73., 0., ICE);
        } else if g.sword > 8 {
            self.slash(chest, 103., (g.sword as f32 - 15.) * 0.22, HONEY);
        }
        if g.parry > 0 {
            let impact = chest + Vec2::X * 63.;
            let t = 1. - g.parry as f32 / 24.;
            self.burst(
                impact,
                if g.perfect { 133. } else { 81. },
                t,
                if g.perfect { HONEY } else { ICE },
            );
            if g.perfect {
                self.ring(impact, 49. + t * 114., CREAM.with_alpha(1. - t), 5.);
                self.spark(impact, 80. * (1. - t), CREAM);
            }
        } else if g.hurt > 0 {
            self.burst(chest, 82., 1. - g.hurt as f32 / 25., FIRE);
        }
        let swing = (g.sword as f32 - 8.).max(0.) / 12.;
        (self.sprite)(
            hero,
            chest + Vec2::X * swing * 12.,
            3.,
            -swing * 0.14 + recoil * 0.31,
        );
        if g.left > 0 {
            let size = if giant { 186. } else { 147. };
            self.shadow(Vec2::new(g.enemy, y), size * 0.85);
            let mut foe = atlas.hero(if giant { 7 } else { 3 }, size);
            foe.flip_x = true;
            if g.windup > 0 {
                let color = if g.slam { FIRE } else { ICE };
                let reach = g.reach();
                let warning = Vec2::new(g.enemy - reach * 0.5, y);
                self.panel(warning, Vec2::new(reach, 13.), color, 0.6);
                self.glow(Vec2::new(g.enemy, y + 73.), 304., color, 1.);
                self.ring(
                    Vec2::new(g.enemy, y + 73.),
                    68. + g.windup as f32,
                    color,
                    1.2,
                );
                let edge = Vec2::new(g.enemy - reach, y);
                self.line(edge - Vec2::Y * 33., edge + Vec2::Y * 112., 17., color, 4.);
                self.spark(edge, 42., CREAM);
                let total = if g.slam { 64 } else { 49 } - s.level;
                self.meter(
                    Vec2::Y * 99.,
                    246.,
                    1. - g.windup as f32 / total as f32,
                    color,
                );
                foe.color = if g.slam {
                    CORAL
                } else {
                    Color::srgb(0.63, 0.93, 1.)
                };
            }
            (self.sprite)(
                foe,
                Vec2::new(g.enemy, y + size * 0.43),
                2.,
                g.windup as f32 * 0.007,
            );
            self.meter(
                Vec2::new(g.enemy, y + size),
                121.,
                g.hp as f32 / g.max_hp as f32,
                CORAL,
            );
            if g.stun > 0 {
                self.token(4, Vec2::new(g.enemy, y + size + 31.), 42.);
            }
        }
        self.stats(&format!(
            "体力 {}    剩余守卫 {}    {} 分",
            s.lives, g.left, s.score
        ));
        let hint = if g.left == 0 {
            "大门开了，向右走！"
        } else if g.hurt > 0 {
            g.advice
        } else if g.parry > 0 && g.perfect {
            "精准格挡！反击 3 点"
        } else if g.windup > 0 && g.slam {
            if g.enemy - g.x > g.reach() {
                "已脱离重砸范围"
            } else {
                "重砸破盾！向左退出红区"
            }
        } else if g.windup > 0 && g.block > 23 + g.windup {
            "持盾等待反击"
        } else if g.windup > 0 && g.block >= g.windup {
            "盾牌尚未恢复，向左退开！"
        } else if g.windup > 0 && g.windup <= 9 {
            "精准时机！现在举盾"
        } else if g.windup > 0 && g.windup <= 23 {
            "现在举盾！"
        } else if g.windup > 0 {
            "蓝光蓄力，准备举盾"
        } else if g.stun > 0 {
            "守卫眩晕，抓紧反击！"
        } else {
            if s.level >= 3 {
                "等守卫出招，再找破绽"
            } else {
                "靠近守卫，挥剑攻击"
            }
        };
        self.panel(
            Vec2::Y * 134.,
            Vec2::new(277., 48.),
            if g.windup == 0 {
                NAVY
            } else if g.slam {
                CORAL
            } else {
                ICE
            },
            15.,
        );
        (self.text)(
            hint,
            Vec2::Y * 134.,
            19.,
            if g.windup > 0 { NAVY } else { HONEY },
        );
        self.guide(
            if g.parry > 0 && g.stun > 0 {
                "靠近守卫，抓紧挥剑！"
            } else if g.block > 23 {
                "银盾已举起"
            } else if g.block > 0 {
                "银盾冷却中"
            } else {
                "银盾就绪"
            },
            &format!(
                "左右移动    {} 挥剑    {} 架盾",
                self.primary, self.secondary
            ),
        );
    }

    pub(super) fn mage(&mut self, g: &mage::Mage, s: &GameSession) {
        use mage::{RUNE_X, TOWER, lane_y};
        let atlas = &self.art.collection;
        if g.freeze > 96 {
            let t = (124 - g.freeze) as f32 / 28.;
            let center = Vec2::new(-182., lane_y(g.lane));
            self.ring(center, 609. * t, ICE.with_alpha(1. - t), 2.5);
        }
        for lane in 0..3 {
            let y = lane_y(lane);
            let closest = g
                .enemies
                .iter()
                .filter(|e| e.lane == lane)
                .map(|e| e.x - TOWER - 49.)
                .fold(f32::INFINITY, f32::min);
            if closest < 184. && g.freeze == 0 {
                let warning = Vec2::new(TOWER, y - 34.);
                let tint = if closest < 90. { CORAL } else { HONEY };
                self.glow(warning, 114. + 16. * (self.t * 8.).sin(), tint, 0.);
                self.disc(warning, Vec2::splat(29.), tint, 5.);
                (self.text)("!", warning, 22., NAVY);
            }
            let color = if g.freeze > 0 {
                Color::srgba(0.32, 0.87, 1., 0.65)
            } else if lane == g.lane {
                HONEY.with_alpha(0.6)
            } else {
                CREAM.with_alpha(0.30)
            };
            self.panel(
                Vec2::new(33., y),
                Vec2::new(615., 79.),
                NAVY.with_alpha(0.5),
                -1.,
            );
            self.line(Vec2::new(-270., y), Vec2::new(340., y), 119., color, 0.);
            let at = Vec2::new(RUNE_X, y);
            let armed = g.runes[lane as usize];
            let tint = if armed { ICE } else { CREAM.with_alpha(0.59) };
            self.ring(at, 29., tint, 1.);
            if armed {
                self.glow(at, 129., ICE, 0.);
                for i in 0..4 {
                    self.spark(
                        at + Vec2::from_angle(self.t * 4. + i as f32 * std::f32::consts::FRAC_PI_2)
                            * 26.,
                        23.,
                        CREAM,
                    );
                }
            }
            (self.sprite)(
                atlas.form(if armed { 7 } else { 1 }, Vec2::splat(21.), tint),
                at,
                1.,
                self.t * f32::from(armed),
            );
            if let Some((row, t)) = g.blast
                && row == lane
            {
                self.burst(at, 82., 1. - t as f32 / 26., ICE);
                let mut p = at;
                for i in 1..=12 {
                    let q = Vec2::new(
                        RUNE_X + i as f32 * 35.,
                        y + 19. * (i as f32 * 4. + self.t * 39.).sin(),
                    );
                    let center = p.midpoint(q);
                    for (width, ink) in [(41., ICE), (12., Color::WHITE)] {
                        self.line(
                            center + (p - q),
                            center + (q - p),
                            width * t as f32 / 26.,
                            ink,
                            4.5,
                        );
                    }
                    p = q;
                }
            }
            let mut tower = atlas.hero(5, 96.);
            if g.hurt > 0 {
                tower.color = CORAL;
            }
            (self.sprite)(tower, Vec2::new(TOWER, y + 11.), 1., 0.);
        }
        (self.sprite)(
            atlas.hero(4, 94.),
            Vec2::new(
                -182. - (g.reload as f32 - 6.).max(0.),
                lane_y(g.lane) + 8. + (self.t * 4.).sin() * 2.,
            ),
            4.,
            (g.reload as f32 - 6.).max(0.) * 0.018,
        );
        for e in &g.enemies {
            let at = Vec2::new(e.x, lane_y(e.lane));
            let mut sprite =
                atlas.hero(if e.giant { 7 } else { 6 }, if e.giant { 84. } else { 62. });
            sprite.flip_x = e.giant;
            if g.freeze > 0 {
                sprite.color = Color::srgb(0.37, 0.86, 1.);
                self.ring(at, 37., ICE, 3.);
                self.spark(at + Vec2::new(22., 21.), 35., CREAM);
            }
            (self.sprite)(sprite, at, 2., 0.);
            if e.giant {
                self.meter(
                    at + Vec2::Y * 45.,
                    68.,
                    e.hp as f32 / (4 + s.level / 4) as f32,
                    CORAL,
                );
            }
        }
        for &(x, lane) in &g.balls {
            let ball = Vec2::new(x, lane_y(lane));
            self.line(ball - Vec2::X * 103., ball + Vec2::X * 13., 54., FIRE, 3.);
            self.glow(ball, 95., HONEY, 4.);
            (self.sprite)(atlas.hero(12, 48.), ball, 5., 0.);
        }
        self.stats(&format!(
            "城防 {}    法力 {}    敌人 {}",
            s.lives,
            g.mana,
            g.enemies.len() + g.left as usize
        ));
        self.meter(Vec2::new(34., 211.), 280., g.mana as f32 / 100., MINT);
        if g.freeze > 0 {
            self.meter(
                Vec2::new(-184., lane_y(g.lane) - 40.),
                68.,
                g.freeze as f32 / 124.,
                ICE,
            );
        }
        self.guide(
            if g.blast.is_some() && g.hits >= 2 {
                "雷阵连锁！击中整路敌人"
            } else if g.freeze > 0 {
                "三路冰封！火球双倍伤害"
            } else if g.mana >= 60 {
                "左右布雷阵 35  ·  冰封 60"
            } else {
                "左右或点圆环布雷阵 35"
            },
            &format!(
                "上下换路    {} 火球    {} 冰封",
                self.primary, self.secondary
            ),
        );
    }

    pub(super) fn dragon(&mut self, g: &dragon::Dragon, s: &GameSession) {
        use dragon::{EXIT, NEST};
        let atlas = &self.art.collection;
        let bob = (self.t * 3.).sin() * 5.;
        self.motes(MINT);
        let mut mother = atlas.hero(11, 123.);
        mother.flip_x = true;
        (self.sprite)(mother, EXIT, 1., 0.);
        for &p in &g.fruit {
            self.token(0, p + Vec2::Y * bob, 44.);
        }
        for &p in &g.cages {
            (self.sprite)(atlas.hero(15, 53.), p, 1., 0.);
            (self.sprite)(atlas.hero(14, 85.), p, 2., 0.);
        }
        for &p in &g.dropped {
            self.ring(p, 29. + bob, HONEY, 2.);
            let dir = (p - g.pos).normalize_or_zero();
            for i in 1..4 {
                let at = g.pos + dir * (43. + i as f32 * 12. + bob);
                if at.distance(g.pos) + 29. < p.distance(g.pos) {
                    self.disc(at, Vec2::splat(10. - i as f32), HONEY, 4.);
                }
            }
            self.glow(p, 110., HONEY, 1.);
            (self.sprite)(atlas.hero(15, 49.), p, 3., 0.);
        }
        for &(_, p) in &g.bats {
            if g.carried > 0 {
                self.glow(p, 83., CORAL, 2.);
            }
            (self.sprite)(atlas.hero(6, 51.), p, 3., bob * 0.02);
        }
        if g.ally {
            self.meter(
                g.pos - Vec2::Y * 42.,
                67.,
                1. - g.breath as f32 / 74.,
                HONEY,
            );
            if g.carried > 0 {
                self.ring(EXIT, 54. + bob, MINT, 1.);
            }
            for i in 0..g.carried {
                let angle = i as f32 * 2.094 + self.t * 2.5;
                let pos = g.pos + Vec2::from_angle(angle) * 42.;
                self.glow(pos, 59., HONEY, 4.);
                (self.sprite)(atlas.hero(15, 35.), pos, 5.1, angle.sin() * 0.17);
            }
            let mut pet = atlas.hero(10, 83.);
            pet.flip_x = g.left;
            (self.sprite)(
                pet,
                g.pet + Vec2::Y * bob,
                4.,
                ((g.pos.x - g.pet.x) * 0.002).clamp(-0.2, 0.2),
            );
        } else {
            (self.sprite)(atlas.hero(9, 105.), NEST, 2., 0.);
            self.token(0, NEST + Vec2::new(36., 43. + bob), 31.);
        }
        if g.rescue > 0 {
            let t = 1. - g.rescue as f32 / 33.;
            let at = g.center.lerp(g.pos, t) + Vec2::Y * (t * std::f32::consts::PI).sin() * 75.;
            self.ring(at, 38. + 13. * t, HONEY.with_alpha(1. - t), 5.2);
            self.spark(at, 69. * (1. - t), CREAM);
        }
        if g.breath > 56 {
            let r = (74 - g.breath) as f32 * 6.;
            self.burst(g.center, 112., r / 108., FIRE);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::FRAC_PI_4 + r * 0.013;
                (self.sprite)(
                    atlas.hero(12, 40.),
                    g.center + Vec2::from_angle(angle) * r,
                    4.,
                    angle,
                );
            }
        }
        let mut hero = atlas.hero(8, 80.);
        hero.flip_x = g.left;
        if self.t < 1. {
            self.ring(g.pos, 43., MINT.with_alpha(1. - self.t), 4.);
        }
        if g.hurt % 10 > 5 {
            hero.color = CORAL;
        }
        (self.sprite)(hero, g.pos + Vec2::Y * bob * 0.33, 5., 0.03 * bob);
        if self.t <= 15. {
            let at = Vec2::new(0., 196.);
            self.panel(at, Vec2::new(146., 26.), NAVY, 14.);
            (self.text)(&format!("速救挑战  {:.1} 秒", 15. - self.t), at, 15., HONEY);
        }
        self.stats(&format!(
            "体力 {}    随行蛋 {}    木笼 {}",
            s.lives,
            g.carried,
            g.cages.len()
        ));
        let hint = if !g.fruit.is_empty() {
            "捡起草地上的草莓"
        } else if !g.ally {
            "到左上角喂绿龙"
        } else if !g.dropped.is_empty() {
            "龙蛋掉了！去金圈捡回来"
        } else if g.carried > 0 && !g.cages.is_empty() {
            "送蛋回巢能回血，也可继续破笼"
        } else if g.cages.is_empty() {
            "回到右上角蓝龙身边！"
        } else if g.breath > 0 {
            "龙息恢复中"
        } else {
            "靠近木笼，喷火破锁"
        };
        self.guide(
            hint,
            &format!(
                "方向移动    {} 喂龙    {} 喷火",
                self.primary, self.secondary
            ),
        );
    }
}
