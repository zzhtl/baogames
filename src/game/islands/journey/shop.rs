use super::{Controls, Journey, SfxKind, Vec2};
use rand::Rng;

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Peach,
    Elixir,
    Gourd,
    Lotus,
    Staff,
    Bracer,
    Spear,
    Twin,
    Cloud,
    Boots,
    Fan,
    Purse,
    Pearl,
    Bell,
    Shield,
    Chest,
}

use Item::*;
pub const GOODS: [(Item, &str, u16, &str); 16] = [
    (Peach, "蟠桃", 35, "立即恢复两点体力，最多六点。"),
    (Elixir, "玉露", 40, "补满五格法力，按上释放定海一击。"),
    (Gourd, "紫金葫芦", 135, "本关首次体力耗尽时，恢复三点体力。"),
    (Lotus, "业火莲", 115, "第三棍引爆火莲，同时击中身边的敌人。"),
    (Staff, "如意棒", 100, "棍子伸长半截，能隔着缺口敲钟、打妖。"),
    (Bracer, "金刚镯", 120, "连击更快，同样时间能多挥六成棍。"),
    (Spear, "火尖枪", 160, "每次近战命中额外造成一点伤害。"),
    (
        Twin,
        "毫毛分身",
        145,
        "召来小猴，每隔一秒自动追击附近的敌人。",
    ),
    (
        Cloud,
        "筋斗云",
        90,
        "空中多翻一次跟头，还能从深谷里跳回来。",
    ),
    (Boots, "追风靴", 75, "跑得更快，逆风时也能冲过长桥。"),
    (Fan, "芭蕉扇", 95, "挥棒产生扇风，吹散身边的妖弹。"),
    (
        Purse,
        "聚宝袋",
        65,
        "扩大拾取范围，散落铜钱与打妖收入翻倍。",
    ),
    (
        Pearl,
        "避水珠",
        80,
        "挡住水弹、地火和风沙，仍要躲开近身攻击。",
    ),
    (Bell, "定魂钟", 115, "定海一击消耗降至三格，定身时间加倍。"),
    (Shield, "龙鳞盾", 85, "抵挡两次伤害。跌入深谷仍会被送回。"),
    (
        Chest,
        "乾坤匣",
        80,
        "开出一件尚未拥有的随机法宝，每关限一次。",
    ),
];

pub const SHOP: Vec2 = Vec2::new(259., 191.);
pub const SPELL: Vec2 = Vec2::new(-255., 191.);
pub const LEAVE: Vec2 = Vec2::new(245., -177.);

pub fn slot(i: usize) -> Vec2 {
    Vec2::new(-246. + (i % 4) as f32 * 164., 104. - (i / 4) as f32 * 61.)
}

pub fn near(p: Vec2, at: Vec2, w: f32, h: f32) -> bool {
    let d = (p - at).abs();
    d.x <= w * 0.5 && d.y <= h * 0.5
}

impl Journey {
    pub fn has(&self, item: Item) -> bool {
        self.owned & (1 << item as usize) != 0
    }

    pub fn price(&self, i: usize) -> u16 {
        let base = GOODS[i].2;
        if self.deals.contains(&i) {
            base * 3 / 5
        } else {
            base
        }
    }

    pub fn shop_input(&mut self, c: Controls) -> Option<SfxKind> {
        if c.secondary || c.click.is_some_and(|p| near(p, LEAVE, 170., 43.)) {
            self.shopping = false;
            self.notice = None;
            return Some(SfxKind::MenuMove);
        }
        let col = (self.cursor as i32 % 4 + c.direction_pressed.x).rem_euclid(4);
        let row = (self.cursor as i32 / 4 - c.direction_pressed.y).rem_euclid(4);
        self.cursor = (row * 4 + col) as usize;
        if let Some(p) = c.click {
            let i = (0..16).find(|&i| near(p, slot(i), 158., 56.))?;
            if self.cursor != i {
                self.cursor = i;
                self.notice = None;
                return Some(SfxKind::MenuMove);
            }
        } else if !c.primary {
            if c.direction_pressed != Default::default() {
                self.notice = None;
            }
            return None;
        }
        Some(self.buy(self.cursor, &mut rand::thread_rng()))
    }

    pub fn buy(&mut self, i: usize, rng: &mut impl Rng) -> SfxKind {
        let (item, name, _, _) = GOODS[i];
        let price = self.price(i);
        let reject = if self.has(item) {
            Some("这件法宝已买过了")
        } else if self.coins < price {
            Some("铜钱不足，去沿途寻宝吧")
        } else if item == Peach && self.hp >= 6 {
            Some("体力已经满了")
        } else if item == Elixir && self.qi >= 5 {
            Some("法力已经满了")
        } else {
            None
        };
        if let Some(msg) = reject {
            self.tell(msg);
            return SfxKind::Deny;
        }
        let mut reward = name;
        match item {
            Peach => self.hp = (self.hp + 2).min(6),
            Elixir => self.qi = 5,
            _ => {
                let granted = if item == Chest {
                    let choices: Vec<_> = (2..15).filter(|&j| !self.has(GOODS[j].0)).collect();
                    if choices.is_empty() {
                        self.tell("法宝已经集齐");
                        return SfxKind::Deny;
                    }
                    let gift = GOODS[choices[rng.gen_range(0..choices.len())]];
                    reward = gift.1;
                    gift.0
                } else {
                    item
                };
                self.owned |= (1 << item as usize) | (1 << granted as usize);
                if granted == Shield {
                    self.shield += 2;
                }
            }
        }
        self.coins -= price;
        self.tell(format!("获得{reward}！"));
        SfxKind::Powerup
    }
}
