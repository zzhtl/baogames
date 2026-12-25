use super::{
    CORAL, CREAM, Draw, GameSession, HONEY, MINT, NAVY, TileArt, dragon, escort, knight, mage,
    ninja,
};
use bevy::prelude::*;

impl Draw<'_> {
    pub(super) fn escort(&mut self, g: &escort::Escort, s: &GameSession) {
        let atlas = &self.art.collection;
        let bob = (self.t * 3.).sin() * 6.;
        for i in 0..5 {
            let x = (i as f32 * 214. - self.t * 92.).rem_euclid(1070.) - 535.;
            let mut cloud = atlas.token(13, 102.);
            cloud.color = Color::WHITE.with_alpha(0.45);
            (self.sprite)(cloud, Vec2::new(x, 160. * (i as f32 * 2.).cos()), -4., 0.);
        }
        if g.shield > 255 {
            self.disc(
                Vec2::new(-273., 0.),
                Vec2::new(186., 403.),
                MINT.with_alpha(0.54),
                0.,
            );
            self.disc(g.pos, Vec2::splat(94.), MINT.with_alpha(0.4), 0.);
        }
        (self.sprite)(atlas.role(1, 123.), Vec2::new(-278., bob), 1., 0.);
        let mut ship = atlas.role(0, 76.);
        if g.hurt > 0 && g.hurt % 10 < 5 {
            ship.color = CORAL;
        }
        (self.sprite)(ship, g.pos, 4., bob * 0.007);
        for &shot in &g.shots {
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
            (self.sprite)(atlas.role(3, 133.), g.boss, 2., 0.);
            self.meter(
                g.boss + Vec2::Y * 69.,
                125.,
                g.hp as f32 / g.max_hp as f32,
                CORAL,
            );
        }
        self.stats(&format!("护航体力 {}    {} 分", s.lives, s.score));
        let shield = if g.shield > 255 {
            "屏障保护中".into()
        } else if g.shield == 0 {
            format!("{} 护盾", self.secondary)
        } else {
            format!("屏障 {:.1} 秒", g.shield as f32 / 60.)
        };
        self.guide(
            if g.left == 0 {
                "集中火力击退蜂后！"
            } else {
                "拦住机械蜂，守住左边的飞艇"
            },
            &format!("按住 {} 射击    {shield}", self.primary),
        );
    }

    pub(super) fn ninja(&mut self, g: &ninja::Ninja, s: &GameSession) {
        use ninja::{EXIT, STEP, center};
        let atlas = &self.art.collection;
        self.stats(&format!(
            "体力 {}   隐身 {} 次   {} 步",
            s.lives, g.smoke, g.turn
        ));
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
                    self.disc(at, Vec2::splat(12.), HONEY, 0.);
                }
            }
        }
        for (i, &p) in g.guards.iter().enumerate() {
            let dir = g.facing(i).as_vec2();
            let mut guard = atlas.role(5, 58.);
            guard.flip_x = dir.x < 0.;
            (self.sprite)(guard, center(p), 1., 0.);
            (self.sprite)(
                atlas.form(5, Vec2::splat(17.), HONEY),
                center(p) + dir * 30.,
                2.,
                dir.to_angle() - std::f32::consts::FRAC_PI_2,
            );
        }
        for &p in &g.bushes {
            (self.sprite)(atlas.role(7, 59.), center(p), 1., 0.);
        }
        let gate = if g.carrying {
            TileArt::OpenGate
        } else {
            TileArt::ClosedGate
        };
        (self.sprite)(self.art.tile(gate, 67.), center(EXIT), 1., 0.);
        if !g.carrying {
            (self.sprite)(atlas.role(6, 57.), center(g.scroll), 2., 0.);
        }
        let mut cat = atlas.role(4, 62.);
        if g.cloak {
            cat.color = Color::WHITE.with_alpha(0.73);
        }
        (self.sprite)(cat, center(g.pos), 4., 0.);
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
        self.shadow(Vec2::new(g.x, y), 143.);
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
        (self.sprite)(hero, Vec2::new(g.x, y + 65.), 3., 0.);
        if g.left > 0 {
            let size = if giant { 186. } else { 147. };
            self.shadow(Vec2::new(g.enemy, y), size * 0.85);
            let mut foe = atlas.hero(if giant { 7 } else { 3 }, size);
            foe.flip_x = true;
            if g.windup > 0 {
                foe.color = CORAL;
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
        } else if g.windup > 0 && g.block > 23 + g.windup {
            "持盾等待反击"
        } else if g.windup > 0 && g.block >= g.windup {
            "盾牌尚未恢复，向左退开！"
        } else if g.windup > 0 && g.windup <= 22 {
            "现在举盾！"
        } else if g.windup > 0 {
            "敌人正在蓄力"
        } else if g.stun > 0 {
            "守卫眩晕，抓紧反击！"
        } else {
            "靠近守卫，挥剑攻击"
        };
        self.panel(
            Vec2::Y * 134.,
            Vec2::new(277., 48.),
            if g.windup > 0 { CORAL } else { NAVY },
            15.,
        );
        (self.text)(
            hint,
            Vec2::Y * 134.,
            19.,
            if g.windup > 0 { NAVY } else { HONEY },
        );
        self.guide(
            if g.block > 23 {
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
        use mage::{TOWER, lane_y};
        let atlas = &self.art.collection;
        for lane in 0..3 {
            let y = lane_y(lane);
            let color = if g.freeze > 0 {
                Color::srgba(0.32, 0.87, 1., 0.65)
            } else if lane == g.lane {
                HONEY.with_alpha(0.6)
            } else {
                CREAM.with_alpha(0.30)
            };
            self.panel(Vec2::new(33., y), Vec2::new(615., 79.), color, 0.);
            let mut tower = atlas.hero(5, 96.);
            if g.hurt > 0 {
                tower.color = CORAL;
            }
            (self.sprite)(tower, Vec2::new(TOWER, y + 11.), 1., 0.);
        }
        (self.sprite)(
            atlas.hero(4, 94.),
            Vec2::new(-182., lane_y(g.lane) + 8.),
            4.,
            0.,
        );
        for e in &g.enemies {
            let at = Vec2::new(e.x, lane_y(e.lane));
            let mut sprite =
                atlas.hero(if e.giant { 7 } else { 6 }, if e.giant { 84. } else { 62. });
            sprite.flip_x = e.giant;
            if g.freeze > 0 {
                sprite.color = Color::srgb(0.37, 0.86, 1.);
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
            (self.sprite)(atlas.hero(12, 48.), Vec2::new(x, lane_y(lane)), 5., 0.);
        }
        self.stats(&format!(
            "城防 {}    法力 {}    敌人 {}",
            s.lives,
            g.mana,
            g.enemies.len() + g.left as usize
        ));
        self.meter(Vec2::new(34., 211.), 280., g.mana as f32 / 100., MINT);
        self.guide(
            if g.freeze > 0 {
                "三路冰封，快发动攻击！"
            } else if g.mana >= 60 {
                "冰封就绪，可冻住三路敌人"
            } else {
                "命中敌人可以恢复法力"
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
        for &(_, p) in &g.bats {
            (self.sprite)(atlas.hero(6, 51.), p, 3., bob * 0.02);
        }
        if g.ally {
            let mut pet = atlas.hero(10, 83.);
            pet.flip_x = g.left;
            (self.sprite)(
                pet,
                g.pos + Vec2::new(if g.left { 55. } else { -55. }, 31. + bob),
                4.,
                0.,
            );
        } else {
            (self.sprite)(atlas.hero(9, 105.), NEST, 2., 0.);
            self.token(0, NEST + Vec2::new(36., 43. + bob), 31.);
        }
        if g.breath > 56 {
            let r = (74 - g.breath) as f32 * 6.;
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::FRAC_PI_4;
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
        if g.hurt % 10 > 5 {
            hero.color = CORAL;
        }
        (self.sprite)(hero, g.pos, 5., 0.);
        self.stats(&format!(
            "体力 {}    待采果 {}    木笼 {}",
            s.lives,
            g.fruit.len(),
            g.cages.len()
        ));
        let hint = if !g.fruit.is_empty() {
            "捡起草地上的草莓"
        } else if !g.ally {
            "到左上角喂绿龙"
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
