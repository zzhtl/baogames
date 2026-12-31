use super::*;
use crate::game::islands::journey::{
    GROUND, Journey, Loot, STEP,
    routes::{LORDS, Quest, WORLDS},
    shop::{self, GOODS, Item},
};

impl Draw<'_> {
    pub(super) fn journey_intro(&mut self, g: &Journey) {
        let art = &self.art.journey;
        let bob = 5. * (self.t * 3.).sin();
        let left = Vec2::new(-142., 79. + bob);
        let right = Vec2::new(151., 76. - bob);
        match g.route.quest {
            Quest::Lotus => {
                (self.sprite)(art.item(8, 150.), left - Vec2::Y * 76., 1., 0.);
                (self.sprite)(art.actor(2, 151.), left, 3., 0.);
                for i in 0..3 {
                    let angle = self.t + i as f32 * std::f32::consts::TAU / 3.;
                    let p = right + Vec2::from_angle(angle) * Vec2::new(86., 57.);
                    self.glow(p, 146., HONEY, 0.);
                    (self.sprite)(art.item(3, 77.), p, 2., 0.);
                }
            }
            Quest::Rescue => {
                (self.sprite)(art.actor(1, 161.), left, 3., -0.06);
                (self.sprite)(art.item(7, 129.), right, 2., 0.);
                (self.sprite)(self.art.collection.hero(14, 198.), right, 3., 0.);
            }
            Quest::Bells => {
                (self.sprite)(art.actor(3, 146.), left + Vec2::X * 48., 3., 0.);
                for phase in [0., 0.5] {
                    let t = (self.t + phase).fract();
                    self.ring(right, 52. + t * 71., HONEY.with_alpha(1. - t), 1.);
                }
                (self.sprite)(art.item(13, 158.), right, 2., bob * 0.04);
            }
            Quest::Hunt => {
                (self.sprite)(art.actor(0, 188.), left, 3., 0.);
                for (i, foe) in g.foes.iter().filter(|f| f.marked).take(2).enumerate() {
                    let at =
                        right + Vec2::new(i as f32 * 119. - 61., if i == 0 { 25. } else { -22. });
                    (self.sprite)(art.actor(foe.art, 114.), at, 2., 0.);
                    self.panel(at + Vec2::Y * 70., Vec2::new(55., 24.), CORAL, 14.);
                    (self.text)("旗手", at + Vec2::Y * 70., 15., INK);
                }
            }
            Quest::Race => {
                self.jet(left, Vec2::X, 186., ICE);
                (self.sprite)(art.actor(1, 168.), left, 3., -0.1);
                for i in 0..3 {
                    let at = right
                        + Vec2::new(
                            i as f32 * 83. - 94.,
                            (self.t * 5. + i as f32 * 1.6).sin() * 30.,
                        );
                    (self.sprite)(art.item(1, 74.), at, 2., 0.);
                }
            }
            Quest::Boss => {
                (self.sprite)(art.actor(3, 138.), left, 3., 0.);
                self.slash(left + Vec2::X * 54., 96., 0., HONEY);
                (self.sprite)(art.lord(g.world, 183.), right, 2., 0.);
            }
        }
        self.panel(
            Vec2::new(0., -139.),
            Vec2::new(672., 213.),
            NAVY.with_alpha(0.96),
            10.,
        );
        (self.text)(
            &format!("{}  ·  {}", WORLDS[g.world], g.route.name),
            Vec2::Y * -63.,
            25.,
            HONEY,
        );
        (self.text)(g.route.story, Vec2::Y * -103., 18., CREAM);
        (self.text)(
            &format!(
                "左右移动   {} 挥棒   {} 二段跳   上 放绝招   下 逛仙市",
                self.primary, self.secondary
            ),
            Vec2::Y * -139.,
            16.,
            MINT,
        );
        let task = if g.route.quest == Quest::Boss {
            format!("击败{}", LORDS[g.world])
        } else {
            g.route.quest.goal().to_owned()
        };
        self.panel(Vec2::Y * -197., Vec2::new(398., 48.), HONEY, 12.);
        (self.text)(
            &format!("{task}    ·    点击或按 {} 出发", self.primary),
            Vec2::Y * -197.,
            19.,
            INK,
        );
    }

    fn shop(&mut self, g: &Journey) {
        let art = &self.art.journey;
        self.panel(
            Vec2::new(0., -18.),
            Vec2::new(680., 454.),
            NAVY.with_alpha(0.96),
            10.,
        );
        (self.sprite)(art.actor(10, 68.), Vec2::new(-287., 174.), 14., 0.);
        (self.text)("土地仙市", Vec2::new(-171., 176.), 26., HONEY);
        (self.text)(
            "本关有效    ·    两件六折",
            Vec2::new(117., 175.),
            17.,
            CREAM,
        );
        for (i, &(item, name, _, _)) in GOODS.iter().enumerate() {
            let pos = shop::slot(i);
            let focus = g.cursor == i;
            let paper = if focus {
                HONEY
            } else if g.has(item) {
                MINT
            } else {
                CREAM
            };
            self.panel(pos, Vec2::new(156., 55.), paper, 11.);
            (self.sprite)(art.item(i, 46.), pos - Vec2::X * 51., 13., 0.);
            let tag = if g.has(item) {
                "已购".into()
            } else if g.deals.contains(&i) {
                format!("特价 {}", g.price(i))
            } else {
                format!("{} 钱", g.price(i))
            };
            (self.text)(name, pos + Vec2::new(23., 11.), 17., INK);
            (self.text)(
                &tag,
                pos + Vec2::new(23., -11.),
                15.,
                if g.deals.contains(&i) && !g.has(item) {
                    Color::srgb(0.65, 0.16, 0.04)
                } else {
                    NAVY
                },
            );
        }
        (self.text)(GOODS[g.cursor].3, Vec2::Y * -128., 17., CREAM);
        let tip = g
            .notice
            .as_ref()
            .map_or("方向键选宝 · 点已选商品或按确认购买", |v| v.0.as_str());
        (self.text)(tip, Vec2::new(-92., -177.), 16., HONEY);
        self.panel(shop::LEAVE, Vec2::new(170., 43.), MINT, 12.);
        (self.text)(
            &format!("{} 继续赶路", self.secondary),
            shop::LEAVE,
            17.,
            INK,
        );
        (self.text)(
            &format!(
                "{} 购买    ·    右键返回    ·    购物时暂停计时",
                self.primary
            ),
            Vec2::Y * -222.,
            15.,
            CREAM,
        );
    }

    fn road(&mut self, g: &Journey) {
        let camera = g.camera();
        let items = &self.art.journey;
        let atlas = &self.art.collection;
        let glow = [MINT, ICE, HONEY, PINK, FIRE, CREAM][g.world];
        self.motes(glow);
        if g.world == 2 {
            for i in 0..14 {
                let at = Vec2::new(
                    (i as f32 * 219. - self.t * 213.).rem_euclid(1200.) - 600.,
                    (i as f32 * 41.).rem_euclid(345.) - 146.,
                );
                self.line(at, at + Vec2::X * 125., 7., CREAM.with_alpha(0.6), -2.);
            }
        }
        if g.world == 1 {
            for i in 0..22 {
                let at = Vec2::new(
                    (i as f32 * 147. - camera * 0.6).rem_euclid(1000.) - 500.,
                    (self.t * 51. + i as f32 * 73.).rem_euclid(430.) - 170.,
                );
                self.ring(at, 5. + (i % 5) as f32, ICE.with_alpha(0.55), -1.);
            }
        }
        for i in -2..g.route.map.len() as i32 + 2 {
            let x = i as f32 * STEP - camera;
            if x.abs() > 594. {
                continue;
            }
            let tile = if i < 0 {
                b'.'
            } else {
                g.route
                    .map
                    .as_bytes()
                    .get(i as usize)
                    .copied()
                    .unwrap_or(b'.')
            };
            let gap = matches!(tile, b'=' | b'~');
            let terrain = |w| items.ledge(g.world, i, w);
            if !gap {
                (self.sprite)(terrain(STEP + 1.), Vec2::new(x, GROUND - 76.), 0., 0.);
            } else {
                for side in [-1., 1.] {
                    let w = STEP * 0.5 - super::super::journey::GAP;
                    let edge = x + side * (STEP - w) * 0.5;
                    (self.sprite)(terrain(w + 1.), Vec2::new(edge, GROUND - 76.), 0., 0.);
                    self.spark(Vec2::new(edge, GROUND + 2.), 23., HONEY);
                }
                self.glow(
                    Vec2::new(x, GROUND - 72.),
                    196.,
                    if g.world == 4 { FIRE } else { ICE },
                    -2.,
                );
            }
            if let Some(y) = g.platform(i as usize, tile) {
                for offset in [-37., 37.] {
                    let mut cloud = atlas.token(13, 89.);
                    cloud.custom_size = Some(Vec2::new(100., 49.));
                    (self.sprite)(cloud, Vec2::new(x + offset, y - 12.), 1., 0.);
                }
                self.panel(Vec2::new(x, y), Vec2::new(142., 6.), glow, 1.3);
            }
            let base = Vec2::new(x, GROUND);
            match tile {
                b'a' => {
                    self.glow(base, 132., MINT, 1.);
                    (self.sprite)(atlas.token(1, 64.), base + Vec2::Y * 21., 2., 0.);
                    for h in [0., 24.] {
                        (self.sprite)(
                            atlas.form(5, Vec2::splat(21.), MINT),
                            base + Vec2::Y * (60. + h + 5. * (self.t * 7.).sin()),
                            2.,
                            0.,
                        );
                    }
                }
                b'u' => {
                    self.line(base - Vec2::Y * 82., base + Vec2::Y * 190., 119., ICE, 1.);
                    for j in 0..10 {
                        let pos = base
                            + Vec2::new(
                                (j as f32 * 3.8).sin() * 37.,
                                (j as f32 * 29. + self.t * 117.).rem_euclid(134.),
                            );
                        self.ring(pos, 9., CREAM, 1.5);
                    }
                }
                b'w' => {
                    let sign = if i % 2 == 0 { 1. } else { -1. };
                    for j in 0..7 {
                        let pos = base
                            + Vec2::new(
                                sign * ((self.t * 178. + j as f32 * 84.).rem_euclid(STEP) - 91.),
                                j as f32 * 12. + 8.,
                            );
                        self.line(pos - Vec2::X * sign * 90., pos, 13., HONEY, 1.);
                        (self.sprite)(
                            atlas.form(5, Vec2::splat(13.), CREAM),
                            pos,
                            2.,
                            -sign * std::f32::consts::FRAC_PI_2,
                        );
                    }
                }
                b'l' => {
                    let hot = g.vent(i as usize) > 55;
                    self.panel(
                        base + Vec2::Y * if hot { 19. } else { 3. },
                        Vec2::new(181., if hot { 41. } else { 8. }),
                        if hot { FIRE } else { HONEY },
                        1.,
                    );
                    for j in 0..11 {
                        let t = (j as f32 * 0.36 + self.t * 1.65).fract();
                        self.spark(
                            base + Vec2::new(16. * (j as f32 - 5.), t * 75.),
                            24. * (1. - t),
                            HONEY,
                        );
                    }
                }
                b'z' => {
                    (self.sprite)(atlas.explorer_art(13, 97.), base + Vec2::Y * 240., 1., 0.);
                    if g.curse
                        .is_some_and(|(p, t)| (p.x - i as f32 * STEP).abs() < 1. && t < 13)
                    {
                        self.line(base, base + Vec2::Y * 330., 42., ICE, 4.);
                        self.line(base, base + Vec2::Y * 330., 13., CREAM, 4.1);
                    }
                }
                _ => {}
            }
            if tile == b'!' {
                let phase = g.vent(i as usize);
                let active = phase >= 98;
                let color = if g.world == 1 { ICE } else { FIRE };
                let base = Vec2::new(x, GROUND);
                self.disc(
                    base,
                    Vec2::new(77., 21.),
                    if phase >= 65 { CORAL } else { NAVY },
                    1.,
                );
                if active {
                    self.line(
                        base - Vec2::Y * 40.,
                        base + Vec2::Y * 149.,
                        101.,
                        color,
                        1.1,
                    );
                    for j in 0..3 {
                        let at = base
                            + Vec2::new(
                                (j as f32 - 1.) * 23.,
                                29. + (self.t * 13. + j as f32).sin() * 13.,
                            );
                        (self.sprite)(
                            atlas.token(if g.world == 1 { 18 } else { 17 }, 59.),
                            at,
                            2.,
                            0.,
                        );
                    }
                } else if phase > 60 {
                    self.ring(base + Vec2::Y * 33., 28., CORAL, 1.);
                    (self.text)("!", base + Vec2::Y * 34., 32., CREAM);
                }
            }
            if tile == b'm' {
                (self.sprite)(items.actor(11, 138.), Vec2::new(x, GROUND + 68.), 1., 0.);
                (self.sprite)(
                    items.actor(10, 83.),
                    Vec2::new(x + 42., GROUND + 42.),
                    2.,
                    0.,
                );
            }
        }
        let gate = Vec2::new(g.finish() - camera, GROUND + 55.);
        if gate.x < 555. {
            let open = g.collected == g.total;
            if open {
                self.glow(gate, 213., HONEY, 0.);
            }
            (self.sprite)(
                self.art.tile(
                    if open {
                        TileArt::OpenGate
                    } else {
                        TileArt::ClosedGate
                    },
                    115.,
                ),
                gate,
                2.,
                0.,
            );
        }
        for thing in &g.loot {
            let at = thing.at - Vec2::X * camera;
            if at.x.abs() > 534. {
                continue;
            }
            let bob = Vec2::Y * (self.t * 3.6 + thing.at.x).sin() * 4.;
            if thing.loot == Loot::Lantern {
                for up in [true, false] {
                    let pos = at + Vec2::Y * if up { 65. } else { -60. };
                    let mut lantern = atlas.token(22, 58.);
                    if up == g.lantern_high() {
                        self.glow(pos, 114., HONEY, 1.);
                    } else {
                        lantern.color = Color::WHITE.with_alpha(0.38);
                    }
                    (self.sprite)(lantern, pos, 2., 0.);
                }
                continue;
            }
            if thing.loot == Loot::Coin {
                self.disc(
                    at + bob,
                    Vec2::splat(23.),
                    Color::srgb(0.58, 0.27, 0.04),
                    2.,
                );
                self.disc(at + bob, Vec2::splat(18.), HONEY, 2.1);
                self.panel(at + bob, Vec2::splat(6.), INK, 2.2);
                self.spark(at + bob + Vec2::new(-6., 7.), 13., CREAM);
                continue;
            }
            let icon = match thing.loot {
                Loot::Lotus => 3,
                Loot::Bell => 13,
                Loot::Chest => 15,
                Loot::Cage => 7,
                Loot::Peach => 0,
                Loot::Sand => 1,
                _ => unreachable!(),
            };
            self.glow(at, 115., HONEY, 1.4);
            (self.sprite)(items.item(icon, 54.), at + bob, 2., 0.);
            if thing.loot == Loot::Cage {
                (self.sprite)(atlas.hero(14, 79.), at, 2.4, 0.);
            }
        }
    }
}

impl Draw<'_> {
    pub(super) fn journey(&mut self, g: &Journey, s: &GameSession) {
        let art = &self.art.journey;
        self.stats(&format!(
            "体力 {}     铜钱 {}     {} 分",
            g.hp, g.coins, s.score
        ));
        if g.shopping {
            self.shop(g);
            return;
        }
        self.road(g);
        let shift = Vec2::X * g.camera();
        let goal = if g.route.quest == Quest::Race {
            format!("倒计时 {} 秒", g.time_left.div_ceil(60))
        } else if g.collected == g.total {
            "前往右侧山门".into()
        } else {
            format!("{} {}/{}", g.route.quest.goal(), g.collected, g.total)
        };
        for (p, w, text, ink) in [
            (shop::SHOP, 148., "下  仙市".to_owned(), HONEY),
            (
                shop::SPELL,
                158.,
                format!("上  定海 {}/{}", g.qi, g.spell_cost()),
                if g.qi >= g.spell_cost() { MINT } else { CREAM },
            ),
            (
                Vec2::new(4., 191.),
                326.,
                format!("{}  ·  {}", g.route.name, goal),
                CREAM,
            ),
        ] {
            self.panel(p, Vec2::new(w, 34.), NAVY.with_alpha(0.91), 14.);
            (self.text)(&text, p, 16., ink);
        }
        self.meter(
            Vec2::new(4., 166.),
            315.,
            (g.pos.x / g.finish()).clamp(0., 1.),
            MINT,
        );
        let mut slot = 0;
        for (i, &(item, _, _, _)) in GOODS.iter().enumerate().take(15) {
            if g.has(item) {
                let at = Vec2::new(-316. + slot as f32 * 33., -186.);
                self.disc(at, Vec2::splat(33.), NAVY, 12.);
                (self.sprite)(art.item(i, 26.), at, 13., 0.);
                slot += 1;
            }
        }
        let hero = g.pos - shift;
        for f in &g.foes {
            let p = f.at - shift;
            if p.x.abs() > 576. {
                continue;
            }
            let h = if f.boss {
                137.
            } else if f.marked {
                88.
            } else {
                68.
            };
            let mut enemy = if f.boss {
                art.lord(g.world, h)
            } else {
                art.actor(f.art, h)
            };
            enemy.flip_x = g.pos.x > f.at.x;
            if f.barrier > 0 {
                self.glow(p, 256., HONEY, 1.);
                self.ring(p, 88., HONEY, 5.1);
                self.ring(p, 92. + f.barrier as f32 * 0.7, CREAM.with_alpha(0.55), 5.1);
            }
            if f.flash > 0 {
                enemy.color = CORAL;
            } else if g.frozen > 0 {
                enemy.color = ICE;
                self.ring(p, h * 0.62, ICE, 3.);
            }
            self.shadow(Vec2::new(p.x, GROUND), h * 0.9);
            if f.wait <= 30 && g.frozen == 0 {
                self.glow(p, 2. * h, FIRE, 2.);
                self.ring(p, h * 0.55 + f.wait as f32, CORAL, 3.2);
                self.line(p, f.aim - shift, 15., CORAL, 2.9);
            }
            (self.sprite)(
                enemy,
                p,
                3.,
                if f.dash.abs() > 1. {
                    f.dash * 0.012
                } else {
                    0.
                },
            );
            let bar = p + Vec2::Y * (h * 0.55);
            self.meter(bar, h, f.hp as f32 / f.max as f32, CORAL);
            if f.boss {
                let label = Vec2::new(p.x.clamp(-264., 264.), (bar.y + 23.).min(130.));
                self.panel(label, Vec2::new(130., 26.), NAVY, 14.);
                (self.text)(
                    if f.barrier > 0 {
                        "金罩护体"
                    } else {
                        LORDS[g.world]
                    },
                    label,
                    16.,
                    HONEY,
                );
            } else if f.marked {
                self.panel(bar + Vec2::Y * 22., Vec2::new(53., 24.), CORAL, 14.);
                (self.text)("旗手", bar + Vec2::Y * 22., 15., INK);
            }
        }
        for shot in &g.shots {
            let p = shot.pos - shift;
            self.line(
                p - shot.velocity * 24.,
                p + shot.velocity * 8.,
                38.,
                if shot.water { ICE } else { FIRE },
                4.,
            );
            (self.sprite)(
                art.item(if shot.water { 12 } else { 3 }, 32.),
                p,
                4.1,
                self.t,
            );
        }
        if let Some((at, t)) = g.curse {
            self.disc(at - shift, Vec2::splat(162.), PINK.with_alpha(0.26), 2.8);
            self.ring(at - shift, 81., CORAL, 5.);
            self.ring(at - shift, t as f32 * 1.95, FIRE, 5.);
        }
        let attacking = g.swing > if g.has(Item::Bracer) { 4 } else { 9 };
        let running = g.running && g.vy == 0. && (self.t * 12.).sin() > 0.;
        let pose = if attacking {
            3
        } else if g.jumps > 0 {
            2
        } else if running {
            1
        } else {
            0
        };
        let mut monkey = art.actor(pose, if attacking { 66. } else { 79. });
        monkey.flip_x = g.face < 0.;
        if g.hurt > 0 && g.hurt % 10 < 4 {
            monkey.color = CREAM.with_alpha(0.56);
        }
        let p = hero + Vec2::Y * 38.;
        if g.jumps == 0 {
            self.shadow(hero, 85.);
        }
        if g.companion() {
            (self.sprite)(
                art.item(7, 43.),
                p + Vec2::new(-g.face * 57., 49. + (self.t * 5.).sin() * 6.),
                4.,
                0.,
            );
        }
        if g.jumps > 1 {
            (self.sprite)(art.item(8, 83.), hero - Vec2::Y * 5., 4., 0.);
        }
        if attacking {
            let radius = g.reach();
            let end = p + Vec2::X * g.face * radius;
            self.line(p, end, 22., HONEY, 4.4);
            self.slash(
                p,
                radius,
                if g.face > 0. {
                    0.
                } else {
                    std::f32::consts::PI
                },
                if g.combo == 3 { FIRE } else { HONEY },
            );
        }
        (self.sprite)(
            monkey,
            p + Vec2::X * if attacking { 19. * g.face } else { 0. },
            5.,
            g.vy * 0.012 * g.face,
        );
        if g.shield > 0 {
            self.ring(p, 51., ICE, 5.1);
            (self.sprite)(art.item(14, 26.), p + Vec2::new(-43., 44.), 5.2, 0.);
        }
        if let Some((point, t)) = g.impact {
            self.burst(
                point - shift,
                if t > 11 { 87. } else { 49. },
                1. - t as f32 / 20.,
                HONEY,
            );
        }
        if g.spell > 0 {
            let t = 1. - g.spell as f32 / 25.;
            self.ring(p, 327. * t, ICE.with_alpha(1. - t), 6.);
            self.burst(p, 126., t, MINT);
        }
        let hazard = g.route.map.bytes().enumerate().find_map(|(i, tile)| {
            if !(0.0..236.).contains(&(i as f32 * STEP - g.pos.x)) {
                return None;
            }
            match tile {
                b'a' => Some("踩上弹跳花，借力飞跃断桥"),
                b'u' => Some("跳进气泡柱，向上借力"),
                b'w' => Some("留意沙流，起跳避开逆风"),
                b'i' => Some("两盏灯，碰到亮的那盏送护盾"),
                b'l' => Some("熔岩涨潮，跳上云台！"),
                b'z' => Some("雷云落电，跳出红圈"),
                _ => None,
            }
        });
        let notice = g.notice.as_ref().map(|v| v.0.as_str());
        let hint = if g.pos.x > g.finish() - 173. && g.collected < g.total {
            "山门未开，往左找遗漏的目标"
        } else if g.collected == g.total && g.total > 0 {
            "山门已开，向右出发！"
        } else if let Some(message) = notice {
            message
        } else if let Some(warn) = hazard {
            warn
        } else if g
            .foes
            .iter()
            .any(|f| f.boss && (f.at.x - g.pos.x).abs() < 365.)
        {
            if g.frozen > 0 {
                "首领定身中，抓紧连击！"
            } else {
                "跳过攻击，打满法力按上定身"
            }
        } else if g
            .loot
            .iter()
            .any(|l| l.loot == Loot::Chest && (l.at.x - g.pos.x).abs() < 245.)
        {
            "二段跳上云台，开启奇遇宝箱"
        } else {
            match g.route.quest {
                Quest::Race => "蓝瓶加时，赶在沙漏见底前过门",
                Quest::Hunt => "红旗妖兵必须全部击败",
                Quest::Lotus => "跳上云台，采齐金莲",
                Quest::Bells => "敲钟能让附近妖怪定身",
                Quest::Rescue => "挥棒破笼，小猴会帮你打妖",
                Quest::Boss => "击败守关首领，取回路引",
            }
        };
        self.guide(
            hint,
            &format!(
                "{} 连击   {} 跳跃   上 绝招   下 仙市",
                self.primary, self.secondary
            ),
        );
    }
}
