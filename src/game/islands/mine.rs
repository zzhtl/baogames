use super::{Controls, GameSession, SfxKind};

pub(super) const CHAPTERS: [(&str, &str); 20] = [
    ("最后一班矿车", "矿洞开始摇晃！跟着蓝宝石，跳过第一处断轨。"),
    ("黄金钻头", "前方落石封路。看见裂纹就开钻头，撞碎矿墙。"),
    ("水晶走廊", "断轨上有悬石！先起跳，接着在空中开钻。"),
    (
        "地下河",
        "河水冲走了枕木。连收三颗宝石，护罩能替你挡一次撞击。",
    ),
    ("矿工的记号", "沿着宝石找出口，分清断轨和挡路的矿墙。"),
    ("黑岩层", "矿车越来越快。等接近矿墙再开钻。"),
    ("回声长廊", "洞里传来敲击声，有伙伴还没来得及撤离。"),
    ("红石隧道", "穿过岩层去接同伴，留意钻头的冷却时间。"),
    ("熔岩裂谷", "岩浆烧断了铁轨，沿着上方宝石跳过去。"),
    ("避难站", "穿过最后一堵墙，给避难站送去蓝宝石。"),
    ("重启矿灯", "矿灯重新亮起，第二条隧道通往地面。"),
    ("斜坡加速", "矿车冲下斜坡。钻开挡路的岩石！"),
    ("高架矿桥", "木桥只剩几截，起跳时看准缺口前沿。"),
    ("地底蓝光", "蓝光里出现了路标，别错过沿途的宝石。"),
    ("断层深处", "矿车进入断层，落地后准备开钻。"),
    ("火山口", "岩壁接连倒下了，别让滚石截断退路。"),
    ("追赶晨光", "远处透进晨光，跳上通往山顶的轨道。"),
    ("山脊快线", "穿过山脊，蓝宝石就能送到地面车站。"),
    ("崩塌前夕", "岩层裂开了，抓住最后一次冲出洞口的机会。"),
    ("重见天日", "出口就在前方！载着宝石冲向终点旗。"),
];

pub(super) const CART_X: f32 = -197.;
pub(super) const RAIL_Y: f32 = -110.;

pub(super) struct Obstacle {
    pub x: f32,
    pub gap: bool,
    pub wall: bool,
    pub cleared: bool,
    pub gem: bool,
}

pub(super) struct Mine {
    pub obstacles: Vec<Obstacle>,
    pub distance: f32,
    pub finish: f32,
    pub speed: f32,
    pub half_gap: f32,
    pub jump: u8,
    pub drill: u8,
    pub hurt: u8,
    pub gems: u32,
    pub chain: u8,
    pub shield: bool,
    pub shields: u8,
    pub gold: u8,
    pub pickup: u8,
    pub landed: u8,
    pub smash: u8,
}

impl Mine {
    pub fn new(level: u8) -> Self {
        let mut x = 160.;
        let mut obstacles = Vec::new();
        for i in 0..(7 + level / 2) {
            x += 335. + ((i as u16 * 7 + level as u16 * 3) % 5) as f32 * 29.;
            let hanging = level >= 3 && i % (if level >= 11 { 3 } else { 5 }) == 2;
            let gap = hanging || (i == 0 && level == 1) || (i * 3 + level) % 7 < 4;
            obstacles.push(Obstacle {
                x,
                gap,
                wall: !gap || hanging,
                cleared: false,
                gem: true,
            });
        }
        Self {
            obstacles,
            distance: 0.,
            finish: x + 315.,
            speed: 3.6 + 0.117 * level as f32,
            half_gap: 42. + 1.66 * level as f32,
            jump: 0,
            drill: 0,
            hurt: 0,
            gems: 0,
            chain: 0,
            shield: false,
            shields: 0,
            gold: 0,
            pickup: 0,
            landed: 0,
            smash: 0,
        }
    }

    pub fn height(&self) -> f32 {
        let t = self.jump as f32 / 48.;
        540. * t * (1. - t)
    }

    pub fn drilling(&self) -> bool {
        self.drill > 22
    }

    pub fn step(&mut self, c: Controls, s: &mut GameSession) -> Option<SfxKind> {
        let mut sound = None;
        let mut advice = "";
        self.pickup = self.pickup.saturating_sub(1);
        self.landed = if self.jump == 1 {
            8
        } else {
            self.landed.saturating_sub(1)
        };
        self.jump = self.jump.saturating_sub(1);
        self.drill = self.drill.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        self.smash = self.smash.saturating_sub(1);
        if self.jump == 0 && !self.drilling() && c.primary {
            self.jump = 48;
            sound = Some(SfxKind::Jump);
        }
        if c.secondary && self.drill == 0 {
            self.drill = 46;
            sound = Some(SfxKind::Powerup);
        }
        self.distance += self.speed;
        let height = self.height();
        let drilling = self.drilling();
        for o in &mut self.obstacles {
            let dx = o.x - self.distance;
            if o.wall
                && !o.cleared
                && dx < if o.gap { 31. } else { 49. }
                && drilling
                && (!o.gap || height > 76.)
            {
                o.wall = false;
                self.smash = 20;
                sound = Some(SfxKind::Explosion);
            }
            // 平地钻墙可以走高线，跳起再钻，空中金晶替代地面宝石。
            let high = !o.gap && height > 105. && drilling;
            if o.gem
                && !o.wall
                && dx.abs() < 22.
                && (high || (height - if o.gap { 127. } else { 0. }).abs() < 37.)
            {
                self.gems += 1;
                if high {
                    self.gold += 1;
                    self.pickup = 28;
                }
                o.gem = false;
                self.chain += 1;
                if self.chain == 3 {
                    self.shield = true;
                    self.shields += 1;
                    self.chain = 0;
                    sound = Some(SfxKind::Powerup);
                } else {
                    sound = Some(SfxKind::Coin);
                }
            }
            if o.gem && dx < -22. {
                o.gem = false;
                self.chain = 0;
            }
            if o.cleared {
                continue;
            }
            let missed = if o.gap {
                if dx < -self.half_gap {
                    o.cleared = true;
                }
                (dx.abs() < self.half_gap && self.jump == 0) || (o.wall && dx < 31.)
            } else if dx < 49. {
                o.cleared = true;
                o.wall
            } else {
                false
            };
            if missed {
                o.cleared = true;
                o.gem = false;
                self.hurt = 36;
                self.chain = 0;
                if self.shield {
                    self.shield = false;
                    sound = Some(SfxKind::Match);
                } else {
                    advice = match (o.gap, o.wall) {
                        (true, true) => "悬石挡路，先跳再开钻",
                        (true, false) => "落入断轨，靠近边缘再跳",
                        _ => "撞到矿墙，提前开钻",
                    };
                    s.lives -= 1;
                    sound = Some(SfxKind::Hit);
                }
            }
        }
        s.score = self.distance as u32 / 5
            + self.gems * 120
            + u32::from(self.gold) * 120
            + u32::from(self.shields) * 90;
        if s.lives == 0 || self.distance >= self.finish {
            s.finished = true;
            s.won = s.lives > 0;
            let result = if !s.won {
                advice
            } else if s.level == 20 {
                "重见天日"
            } else {
                "到达车站"
            };
            s.status = format!("{result}   ·   宝石 {}   ·   {} 分", self.gems, s.score);
        }
        sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    #[test]
    fn the_high_route_awards_one_double_value_gem_only() {
        for high in [false, true] {
            let mut game = Mine::new(2);
            let mut s = session(GameKind::Mine, 2);
            game.obstacles.retain(|o| !o.gap);
            game.distance = game.obstacles[0].x - 19. * game.speed;
            for tick in 0..35 {
                game.step(
                    Controls {
                        primary: high && tick == 0,
                        secondary: tick == 2,
                        ..Default::default()
                    },
                    &mut s,
                );
            }
            assert_eq!((game.gems, game.gold, s.lives), (1, u8::from(high), 3));
        }
    }

    #[test]
    fn a_jump_alone_cannot_break_the_rock_over_a_gap() {
        for drill in [false, true] {
            let mut game = Mine::new(6);
            let mut s = session(GameKind::Mine, 6);
            let rock = game
                .obstacles
                .iter()
                .find(|o| o.gap && o.wall)
                .expect("有悬石")
                .x;
            game.distance = rock - 23. * game.speed;
            game.obstacles.retain(|o| o.x >= rock);
            for frame in 0..50 {
                game.step(
                    Controls {
                        primary: frame == 0,
                        secondary: drill && frame == 9,
                        ..Default::default()
                    },
                    &mut s,
                );
            }
            assert_eq!(s.lives, if drill { 3 } else { 2 });
            assert_eq!(game.gems, u32::from(drill));
        }
    }

    #[test]
    fn collecting_three_gems_protects_exactly_one_missed_obstacle() {
        let mut g = Mine::new(1);
        let mut s = session(GameKind::Mine, 1);
        for _ in 0..900 {
            let Some(next) = g.obstacles.iter().find(|o| !o.cleared) else {
                break;
            };
            let frames = (next.x - g.distance) / g.speed;
            g.step(
                Controls {
                    primary: g.gems < 3 && next.gap && (22.0..=23.).contains(&frames),
                    secondary: g.gems < 3 && next.wall && (16.0..=17.).contains(&frames),
                    ..Default::default()
                },
                &mut s,
            );
            if g.obstacles[4].cleared {
                break;
            }
        }
        assert_eq!((g.gems, s.lives, g.shield), (3, 2, false));
    }

    #[test]
    fn jump_gaps_and_drill_walls_on_every_route() {
        for level in 1..=20 {
            for active in [true, false] {
                let mut game = Mine::new(level);
                let mut s = session(GameKind::Mine, level);
                for _ in 0..2400 {
                    let mut c = Controls::default();
                    if active && let Some(o) = game.obstacles.iter().find(|o| !o.cleared) {
                        let frames = (o.x - game.distance) / game.speed;
                        c.primary = o.gap && (22.0..=23.).contains(&frames);
                        c.secondary = o.wall && (16.0..=17.).contains(&frames);
                    }
                    game.step(c, &mut s);
                    if s.finished {
                        break;
                    }
                }
                assert!(s.finished && s.won == active, "第 {level} 关");
                if active {
                    assert_eq!(s.lives, 3);
                    assert_eq!(game.gems as usize, game.obstacles.len());
                }
            }
        }
    }
}
