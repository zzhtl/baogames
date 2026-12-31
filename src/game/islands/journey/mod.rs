//! 西游记世界 · 云路奇缘。横轴是整关里程，纵轴取角色脚底，时间为 60 Hz 固定步。
mod combat;
#[cfg(any(test, feature = "devtools"))]
mod play;
pub(super) mod routes;
pub(super) mod shop;
#[cfg(test)]
mod tests;

use super::{Controls, GameSession, Goals, SfxKind};
use bevy::prelude::*;
use rand::Rng;
use routes::{Quest, ROUTES, Route};
use shop::Item;

pub const GROUND: f32 = -143.;
pub const STEP: f32 = 182.;
pub const GAP: f32 = 69.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loot {
    Lantern,
    Coin,
    Peach,
    Chest,
    Lotus,
    Cage,
    Bell,
    Sand,
}

pub struct Pickup {
    pub at: Vec2,
    pub loot: Loot,
}

pub struct Foe {
    pub at: Vec2,
    pub home: f32,
    pub art: usize,
    pub boss: bool,
    pub marked: bool,
    pub hp: u8,
    pub max: u8,
    pub flash: u8,
    pub wait: u16,
    pub dash: f32,
    pub aim: Vec2,
    pub phase: u8,
    pub barrier: u8,
    pub enraged: bool,
}

pub struct Shot {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub water: bool,
}

pub struct Journey {
    pub route: &'static Route,
    pub world: usize,
    pub pos: Vec2,
    pub vy: f32,
    pub running: bool,
    pub face: f32,
    pub jumps: u8,
    pub hp: u8,
    pub qi: u8,
    pub shield: u8,
    pub coins: u16,
    pub deals: [usize; 2],
    pub shopping: bool,
    pub cursor: usize,
    pub notice: Option<(String, u16)>,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    pub loot: Vec<Pickup>,
    pub shrine: f32,
    pub visited: bool,
    pub collected: u8,
    pub total: u8,
    pub treasure: bool,
    pub ticks: u32,
    pub time_left: u32,
    pub damage: u8,
    pub hurt: u8,
    pub swing: u8,
    pub combo: u8,
    pub spell: u8,
    pub frozen: u16,
    pub twin: u16,
    pub impact: Option<(Vec2, u8)>,
    pub curse: Option<(Vec2, u8)>,
    pub fortunes: u8,
    owned: u16,
    reborn: bool,
    jump_buffer: u8,
    last_safe: f32,
    combo_left: u8,
    gifts: [u8; 2],
}

impl Journey {
    pub fn new(level: u8) -> Self {
        let route = &ROUTES[level as usize - 1];
        let world = (level as usize - 1) / 6;
        let mut rng = rand::thread_rng();
        let mut game = Self {
            route,
            world,
            pos: Vec2::new(0., GROUND),
            vy: 0.,
            running: false,
            face: 1.,
            jumps: 0,
            hp: 5,
            qi: 2,
            shield: 0,
            coins: 105,
            deals: [rng.gen_range(0..8), rng.gen_range(8..16)],
            shopping: false,
            cursor: 0,
            notice: None,
            foes: vec![],
            shots: vec![],
            loot: vec![],
            shrine: 0.,
            visited: false,
            collected: 0,
            total: 0,
            treasure: false,
            ticks: 0,
            time_left: (route.map.len() as u32 * 46 + 300 - world as u32 * 46),
            damage: 0,
            hurt: 0,
            swing: 0,
            combo: 0,
            spell: 0,
            frozen: 0,
            twin: 0,
            impact: None,
            curse: None,
            fortunes: 0,
            owned: 0,
            reborn: false,
            jump_buffer: 0,
            last_safe: 0.,
            combo_left: 0,
            gifts: [rng.gen_range(0..6), rng.gen_range(0..12)],
        };
        for (i, tile) in route.map.bytes().enumerate() {
            let x = i as f32 * STEP;
            let mut give = |loot, y| {
                game.loot.push(Pickup {
                    at: Vec2::new(x, y),
                    loot,
                })
            };
            match tile {
                b'm' => game.shrine = x,
                b'i' => give(Loot::Lantern, GROUND + 95.),
                b'*' => give(Loot::Lotus, Self::height(i) + 31.),
                b'o' => give(Loot::Bell, Self::height(i) + 35.),
                b'c' => give(Loot::Cage, GROUND + 36.),
                b'r' => give(Loot::Sand, GROUND + 76.),
                b'h' => give(Loot::Chest, Self::height(i) + 32.),
                b'p' => give(Loot::Peach, Self::height(i) + 30.),
                b'e' | b'v' | b'b' | b'd' | b'f' | b'E' | b'T' => {
                    let boss = tile == b'T';
                    let art = match tile {
                        b'T' => routes::BOSS_ART[world],
                        b'v' => 5,
                        b'b' => 6,
                        b'd' => 7,
                        b'f' => 9,
                        b'E' => [4, 6, 4, 9][i % 4],
                        _ => 4,
                    };
                    let hp = if boss {
                        15 + world as u8 * 4
                    } else if tile == b'E' {
                        4 + world as u8 / 2
                    } else {
                        2 + u8::from(world >= 3)
                    };
                    game.foes.push(Foe {
                        at: Vec2::new(x, GROUND + 34.),
                        home: x,
                        art,
                        boss,
                        marked: tile == b'E',
                        hp,
                        max: hp,
                        flash: 0,
                        wait: 56 + (i % 3) as u16 * 13,
                        dash: 0.,
                        aim: Vec2::ZERO,
                        phase: 0,
                        barrier: 0,
                        enraged: false,
                    });
                }
                _ => {}
            }
            if matches!(tile, b'*' | b'o' | b'c' | b'E' | b'T') {
                game.total += 1;
            }
            if i > 0 && i + 1 < route.map.len() && tile != b'm' {
                let high = matches!(tile, b'=' | b'~' | b'!');
                game.loot.push(Pickup {
                    at: Vec2::new(x - 49., GROUND + if high { 122. } else { 36. }),
                    loot: Loot::Coin,
                });
            }
        }
        game
    }

    pub fn finish(&self) -> f32 {
        (self.route.map.len() - 1) as f32 * STEP
    }
    pub fn camera(&self) -> f32 {
        (self.pos.x + 112.).clamp(160., self.finish() - 190.)
    }
    pub fn goals(&self, won: bool) -> Goals {
        Goals::new(
            won,
            ("开宝箱", self.treasure),
            ("无伤通关", won && self.damage == 0),
        )
    }
    pub fn tell(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), 105));
    }

    fn height(i: usize) -> f32 {
        GROUND + [79., 106., 140.][i % 3]
    }
    pub fn platform(&self, i: usize, tile: u8) -> Option<f32> {
        match tile {
            b'l' => Some(GROUND + 83.),
            b'~' => Some(GROUND + 66. + (self.ticks as f32 * 0.042 + i as f32).sin() * 29.),
            b'*' | b'h' | b'o' | b'p' => Some(Self::height(i)),
            _ => None,
        }
    }
    pub fn vent(&self, i: usize) -> u32 {
        (self.ticks + i as u32 * 47) % 144
    }
    pub fn lantern_high(&self) -> bool {
        (self.ticks / 105).is_multiple_of(2)
    }
    pub fn wind(&self) -> f32 {
        if self.world == 2 && !self.has(Item::Pearl) {
            (self.ticks as f32 * 0.024).sin() * 1.35
        } else {
            0.
        }
    }

    fn move_player(&mut self, c: Controls) -> Option<SfxKind> {
        let mut sound = None;
        let dx = c.target.map_or(c.movement.x, |p| {
            ((p.x + self.camera() - self.pos.x) / 14.).clamp(-1., 1.)
        });
        if dx.abs() > 0.08 {
            self.face = dx.signum();
        }
        self.running = dx.abs() > 0.08;
        let speed = if self.has(Item::Boots) { 5.45 } else { 4.15 };
        self.pos.x = (self.pos.x + dx * speed + if self.jumps > 0 { self.wind() } else { 0. })
            .clamp(-75., self.finish() + 37.);
        if c.secondary {
            self.jump_buffer = 6;
        }
        if self.jump_buffer > 0 && self.jumps < 2 + u8::from(self.has(Item::Cloud)) {
            self.jump_buffer = 0;
            self.jumps += 1;
            self.vy = 11.4;
            sound = Some(SfxKind::Jump);
        }
        self.jump_buffer = self.jump_buffer.saturating_sub(1);
        let old = self.pos.y;
        self.vy = (self.vy - if self.world == 1 { 0.405 } else { 0.54 }).max(-13.);
        self.pos.y += self.vy;
        if self.pos.y > 77. {
            self.pos.y = 77.;
            self.vy = 0.;
        }
        let i = (self.pos.x / STEP).round() as usize;
        let tile = self.route.map.as_bytes()[i];
        let delta = (i as f32 * STEP - self.pos.x).abs();
        let gap = matches!(tile, b'=' | b'~') && delta < GAP;
        let mut landing = None;
        if tile == b'w' && !self.has(Item::Pearl) && self.pos.y < GROUND + 80. {
            self.pos.x += if i.is_multiple_of(2) { 1.75 } else { -1.7 };
        }
        if !gap && old >= GROUND && self.pos.y <= GROUND {
            landing = Some(GROUND);
        }
        if let Some(y) = self.platform(i, tile)
            && delta < 72.
            && self.vy <= 0.
            && old >= y - 1.5
            && self.pos.y <= y + 1.5
        {
            landing = Some(y);
        }
        if let Some(y) = landing {
            self.pos.y = y;
            self.vy = 0.;
            self.jumps = 0;
            if !matches!(tile, b'!' | b'~' | b'=') {
                self.last_safe = i as f32 * STEP;
            }
        } else if self.jumps == 0 && self.pos.y < GROUND - 16. {
            self.jumps = 1;
        }
        match tile {
            b'a' if delta < 38. && self.jumps == 0 => {
                self.vy = 15.8;
                self.jumps = 1;
                self.tell("弹跳花 · 借力翻越断桥");
                sound = Some(SfxKind::Jump);
            }
            b'u' if delta < 47. && self.pos.y < GROUND + 90. && self.vy <= 0. => {
                self.vy = 10.7;
                self.jumps = 1;
                self.tell("水柱托举 · 空中还能再跳");
            }
            b'z' if self.curse.is_none() && delta < 85. && self.frozen == 0 => {
                self.curse = Some((Vec2::new(i as f32 * STEP, GROUND + 32.), 32));
            }
            b'l' if self.vent(i) > 55
                && self.pos.y < GROUND + 41.
                && self.hurt == 0
                && !self.has(Item::Pearl) =>
            {
                self.hit("熔岩涨潮，踩云台躲开");
                sound = Some(SfxKind::Hit);
            }
            _ => {}
        }
        if self.pos.y < -226. {
            self.pos = Vec2::new(self.last_safe, GROUND);
            self.vy = 0.;
            self.jumps = 0;
            self.hurt = 0;
            self.hit("坠入深谷，第二跳留到半空");
            sound = Some(SfxKind::Hit);
        } else if tile == b'!'
            && delta < 41.
            && self.pos.y < GROUND + 83.
            && self.vent(i) >= 98
            && !self.has(Item::Pearl)
            && self.hurt == 0
        {
            self.hit("避开喷泉，等红光消退再走");
            sound = Some(SfxKind::Hit);
        }
        sound
    }

    fn fortune(&mut self, which: u8) {
        self.fortunes += 1;
        self.impact = Some((self.pos + Vec2::Y * 42., 20));
        let reward = match which {
            0 => {
                self.shield += 2;
                "天兵护送 · 抵挡两击"
            }
            1 => {
                self.twin = 15 * 60;
                "猴群相助 · 分身助战十五秒"
            }
            2 => {
                self.hp = 6;
                self.qi = 5;
                "瑶池宴 · 体力法力全满"
            }
            3 => {
                self.coins += 110;
                "财神过路 · 赠铜钱 110"
            }
            4 => {
                self.frozen = 9 * 60;
                "时光琥珀 · 妖怪定身九秒"
            }
            _ => {
                for i in 1..=10 {
                    let x = self.pos.x + i as f32 * 36.;
                    let y = GROUND + 42. + (i as f32 * 0.6).sin().abs() * 86.;
                    self.loot.push(Pickup {
                        at: Vec2::new(x, y),
                        loot: Loot::Coin,
                    });
                }
                "金雨架桥 · 追上十枚铜钱"
            }
        };
        self.tell(reward);
    }

    fn collect(&mut self, score: &mut u32) -> Option<SfxKind> {
        let mut sound = None;
        let center = self.pos + Vec2::Y * 35.;
        let reach = self.reach();
        let purse = self.has(Item::Purse);
        let mut chest = false;
        let mut message = None;
        let high_light = self.lantern_high();
        self.loot.retain(|item| {
            let d = item.at - center;
            let touch = match item.loot {
                Loot::Lantern => d.x.abs() < 36. && ((center.y > GROUND + 96.) == high_light),
                Loot::Cage | Loot::Bell => {
                    self.swing > 0
                        && d.y.abs() < 65.
                        && (-32.0..=reach).contains(&(d.x * self.face))
                }
                Loot::Coin if purse => d.length() < 123.,
                Loot::Peach if self.hp == 6 => false,
                _ => d.length() < 49.,
            };
            if !touch {
                return true;
            }
            match item.loot {
                Loot::Lantern => {
                    self.shield += 1;
                    *score += 190;
                    message = Some("找到真灯 · 获得一次护盾");
                }
                Loot::Coin => {
                    self.coins += if purse { 22 } else { 11 };
                    *score += 25;
                    sound.get_or_insert(SfxKind::Coin);
                }
                Loot::Peach => {
                    self.hp = (self.hp + 2).min(6);
                    message = Some("蟠桃补充体力");
                }
                Loot::Chest => {
                    chest = true;
                    self.treasure = true;
                    *score += 350;
                }
                Loot::Sand => {
                    self.time_left += 150;
                    message = Some("流沙回转 · 加时 2.5 秒");
                    *score += 120;
                }
                Loot::Cage | Loot::Bell | Loot::Lotus => {
                    self.collected += 1;
                    *score += 180;
                    self.qi = (self.qi + 1).min(5);
                    if item.loot == Loot::Bell {
                        self.frozen = self.frozen.max(96);
                    }
                    if item.loot == Loot::Cage {
                        self.twin = self.twin.max(300);
                    }
                    self.impact = Some((item.at, 20));
                    sound = Some(SfxKind::Match);
                }
            }
            false
        });
        if let Some(m) = message {
            self.tell(m);
            sound = Some(SfxKind::Powerup);
        }
        if chest {
            self.fortune(self.gifts[0]);
            sound = Some(SfxKind::Powerup);
        }
        if !self.visited && self.pos.x >= self.shrine - 45. {
            self.visited = true;
            self.hp = (self.hp + 1).min(6);
            self.coins += 40;
            if self.gifts[1] < 6 {
                self.fortune(self.gifts[1]);
            } else {
                self.tell("土地庙 · 补体力，领 40 钱，下键逛仙市");
            }
            sound = Some(SfxKind::Powerup);
        }
        sound
    }

    pub fn step(&mut self, mut c: Controls, s: &mut GameSession) -> Option<SfxKind> {
        self.notice = self
            .notice
            .take()
            .and_then(|(m, t)| t.checked_sub(1).map(|t| (m, t)));
        if self.shopping {
            return self.shop_input(c);
        }
        if c.direction_pressed.y < 0
            || c.click
                .is_some_and(|p| shop::near(p, shop::SHOP, 148., 36.))
        {
            self.shopping = true;
            self.notice = None;
            self.jump_buffer = 0;
            return Some(SfxKind::MenuConfirm);
        }
        if c.click
            .is_some_and(|p| shop::near(p, shop::SPELL, 158., 36.))
        {
            c.direction_pressed.y = 1;
            c.primary = false;
            c.held = false;
            c.target = None;
        }
        self.ticks += 1;
        self.impact = self
            .impact
            .and_then(|(p, t)| t.checked_sub(1).map(|t| (p, t)));
        self.hurt = self.hurt.saturating_sub(1);
        self.twin = self.twin.saturating_sub(1);
        self.frozen = self.frozen.saturating_sub(1);
        self.spell = self.spell.saturating_sub(1);
        if self.route.quest == Quest::Race {
            self.time_left = self.time_left.saturating_sub(1);
        }
        let mut sound = self.move_player(c);
        if self.hp > 0 {
            sound = self.combat(c, &mut s.score).or(sound);
        }
        if self.hp > 0 {
            sound = self.collect(&mut s.score).or(sound);
        }
        s.lives = self.hp as i32;
        if self.hp == 0 || self.time_left == 0 {
            s.finished = true;
            s.status = if self.hp == 0 {
                self.notice
                    .as_ref()
                    .map(|n| n.0.clone())
                    .unwrap_or_default()
            } else {
                "沙漏见底，试试追风靴和沿路的蓝瓶".into()
            };
        } else if self.pos.x >= self.finish() - 38.
            && self.collected == self.total
            && self.pos.y < GROUND + 95.
        {
            s.finished = true;
            s.won = true;
            s.score += u32::from(self.hp) * 100 + 500;
            let end = routes::ENDINGS[s.level as usize - 1];
            s.status = format!("{end}  ·  奇遇 {} 次  ·  {} 分", self.fortunes, s.score);
        }
        sound
    }
}
