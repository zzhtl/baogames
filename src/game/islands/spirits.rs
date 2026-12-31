use super::{Controls, GameSession, SfxKind};
use bevy::prelude::*;

pub(super) const CHAPTERS: [(&str, &str); 10] = [
    ("失色的月湖", "守护者沉睡了。带上火星灵，赢得林岩熊的信任。"),
    ("烫脚的小径", "熔角羊守着山口，试试让水星灵迎战。"),
    ("逆流而上", "跟着逐浪鲸游向瀑布。木星灵能克制水流。"),
    ("云端来信", "叶羽鸮带来一封信，信封上印着三枚星印。"),
    ("林间试炼", "林岩熊学会了变换属性。留意它的下一招。"),
    ("火种", "熔角羊看护着第一枚星印，格挡它的重击。"),
    ("深水星光", "第二枚星印在湖底，逐浪鲸会改变水流的方向。"),
    ("月下之约", "拿到叶羽鸮的最后一枚星印，就能召唤守护者。"),
    ("湖中的影子", "云龙的倒影现身了。三只伙伴要轮流上场。"),
    ("守护者苏醒", "云龙正在失去星光。用三种力量唤醒它！"),
];

pub(super) const NAMES: [&str; 8] = [
    "花芽鹿",
    "焰尾狸",
    "泡泡螈",
    "林岩熊",
    "熔角羊",
    "逐浪鲸",
    "叶羽鸮",
    "紫霄云龙",
];
pub(super) const ELEMENTS: [&str; 3] = ["木", "火", "水"];
pub(super) const TEAM_HP: u16 = 55;
pub(super) const ACTION_SIZE: Vec2 = Vec2::new(159., 58.);

pub(super) fn action_pos(i: usize) -> Vec2 {
    Vec2::new((i as f32 - 1.5) * 171., -194.)
}

pub(super) struct Duel {
    pub ally: usize,
    pub foe: usize,
    pub hp: u16,
    pub foe_hp: u16,
    pub max_hp: u16,
    pub charge: u8,
    pub seals: u8,
    pub combined: bool,
    pub countered: bool,
    pub choice: usize,
    pub turn: usize,
    pub animation: u8,
    pub message: String,
    level: u8,
}

impl Duel {
    pub fn new(level: u8) -> Self {
        let max_hp = 26 + 8 * level as u16;
        Self {
            ally: 1,
            foe: [3, 4, 5, 6, 3, 4, 5, 6, 7, 7][level as usize - 1],
            hp: TEAM_HP,
            foe_hp: max_hp,
            max_hp,
            charge: 0,
            seals: 0,
            combined: false,
            countered: false,
            choice: 0,
            turn: 0,
            animation: 0,
            message: "木攻回血，火攻增伤，水减伤。集齐三色印记可合击！".into(),
            level,
        }
    }

    pub fn element(&self) -> usize {
        let shifts = match self.level {
            1..=4 => 0,
            5..=7 => self.turn / 2,
            _ => self.turn,
        };
        (self.foe + shifts) % 3
    }

    pub fn advantage(&self) -> bool {
        self.ally == (self.element() + 1) % 3
    }

    pub fn heavy(&self) -> bool {
        (self.turn + 1).is_multiple_of(if self.level >= 8 { 2 } else { 3 })
    }

    pub fn linked(&self) -> bool {
        self.seals == 0b111
    }

    pub fn special(&self) -> u16 {
        if self.linked() { 48 } else { self.strike() * 3 }
    }

    pub fn incoming(&self) -> u16 {
        let power = 5 + self.level as u16 / 2;
        let damage = if self.heavy() {
            power * 2 + 3
        } else {
            power - 2 * self.advantage() as u16
        };
        if self.ally == 2 {
            damage.saturating_sub(3)
        } else {
            damage
        }
    }

    pub fn strike(&self) -> u16 {
        let damage = if self.advantage() {
            12
        } else if self.ally == self.element() {
            8
        } else {
            6
        };
        damage + if self.ally == 1 { 2 } else { 0 }
    }

    pub fn step(&mut self, input: Controls, session: &mut GameSession) -> Option<SfxKind> {
        // 先播放我方动作，再结算反击。动画中不接受第二次选招。
        if self.animation > 0 {
            self.animation -= 1;
            match self.animation {
                30 => {
                    let damage = match self.choice {
                        1 if self.heavy() => 5,
                        1 => 0,
                        2 => self.special(),
                        _ => self.strike(),
                    };
                    self.combined |= self.choice == 2 && self.linked();
                    self.countered |= self.choice == 1 && self.heavy();
                    self.foe_hp = self.foe_hp.saturating_sub(damage);
                    self.message = if self.choice == 2 && self.linked() {
                        "三星灵合击！造成 48 点伤害，打断对手反击".into()
                    } else if self.choice == 0 && self.ally == 0 {
                        let heal = 4.min(TEAM_HP - self.hp);
                        self.hp += heal;
                        format!("藤叶斩造成 {damage} 点伤害，恢复 {heal} 点体力")
                    } else if self.choice == 1 {
                        if self.heavy() {
                            "完美格挡，反弹 5 点伤害！"
                        } else {
                            "架起护盾，减轻伤害"
                        }
                        .into()
                    } else {
                        format!("{}击中对手，造成 {damage} 点伤害！", NAMES[self.ally])
                    };
                    return Some(if self.choice == 2 {
                        SfxKind::Powerup
                    } else {
                        SfxKind::Hit
                    });
                }
                10 if self.foe_hp > 0
                    && !(self.choice == 1 && self.heavy() || self.choice == 2 && self.linked()) =>
                {
                    let damage = if self.choice == 1 {
                        self.incoming() / 2
                    } else {
                        self.incoming()
                    };
                    self.hp = self.hp.saturating_sub(damage);
                    self.message = format!("{}反击，队伍体力减少 {damage}", NAMES[self.foe]);
                    return Some(SfxKind::Stomp);
                }
                0 => {
                    if self.choice == 2 {
                        self.seals = 0;
                        self.charge = 0;
                    }
                    session.score = u32::from(self.max_hp - self.foe_hp) * 10;
                    if self.foe_hp == 0 || self.hp == 0 {
                        session.finished = true;
                        session.won = self.foe_hp == 0;
                        if session.won {
                            session.score += u32::from(self.hp) * 10;
                        }
                        let result = match (session.won, self.level) {
                            (true, 10) => "云龙苏醒，月湖重现星光",
                            (true, _) => "获得了守护者的信任",
                            _ if self.heavy() => "重击回合，用格挡反弹",
                            _ => "换水伙伴减伤，木伙伴回血",
                        };
                        session.status = format!("{result}  ·  {} 回合", self.turn + 1);
                    } else {
                        self.choice = 0;
                        self.turn += 1;
                    }
                }
                _ => {}
            }
            return None;
        }
        let clicked = input.click.and_then(|p| {
            (0..4).find(|&i| Rect::from_center_size(action_pos(i), ACTION_SIZE).contains(p))
        });
        if input.secondary || clicked == Some(3) {
            self.ally = (self.ally + 1) % 3;
            self.message = format!(
                "{}上场！{}属性攻击造成 {} 点伤害",
                NAMES[self.ally],
                ELEMENTS[self.ally],
                self.strike()
            );
            return Some(SfxKind::Flip);
        }
        self.choice = (self.choice as i32 + input.direction_pressed.x).rem_euclid(3) as usize;
        if let Some(i) = clicked {
            self.choice = i;
        } else if !input.primary || input.click.is_some() {
            return None;
        }
        if self.choice == 2 && self.charge < 3 {
            self.message = "星力还没满，攻击或格挡都能积攒星力".into();
            return Some(SfxKind::Deny);
        }
        if self.choice != 2 {
            self.seals |= 1 << self.ally;
            self.charge = (self.charge + 1).min(3);
        }
        self.message = match self.choice {
            1 => "准备格挡！".into(),
            2 if self.linked() => "三色合击！木、火、水一起出击！".into(),
            2 => format!("{}发动星力爆发！", NAMES[self.ally]),
            _ => format!("{}进攻！", NAMES[self.ally]),
        };
        self.animation = 48;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{islands::session, model::GameKind};

    fn play(d: &mut Duel, s: &mut GameSession, i: usize) {
        d.step(
            Controls {
                click: Some(action_pos(i)),
                primary: true,
                ..default()
            },
            s,
        );
        for _ in 0..48 {
            d.step(default(), s);
        }
    }

    #[test]
    fn three_elements_unlock_a_team_attack_that_cancels_the_counter() {
        let mut d = Duel::new(10);
        let mut s = session(GameKind::Spirits, 10);
        for i in [0, 3, 1, 3, 0] {
            play(&mut d, &mut s, i);
        }
        assert!(d.linked());
        assert!(d.heavy());
        let (hp, foe) = (d.hp, d.foe_hp);
        play(&mut d, &mut s, 2);
        assert_eq!((d.hp, d.foe_hp, d.charge), (hp, foe - 48, 0));
        assert!(!d.linked());
        assert!(d.combined && d.countered);
    }

    #[test]
    fn swapping_and_rejected_special_do_not_consume_a_turn() {
        let mut d = Duel::new(1);
        let mut s = session(GameKind::Spirits, 1);
        play(&mut d, &mut s, 3);
        assert_eq!(d.ally, 2);
        play(&mut d, &mut s, 2);
        assert_eq!((d.hp, d.turn, d.charge), (TEAM_HP, 0, 0));
        assert_eq!(d.foe_hp, d.max_hp);
    }

    #[test]
    fn match_elements_and_counter_heavy_attacks_to_win_every_duel() {
        for level in 1..=10 {
            let mut d = Duel::new(level);
            let mut s = session(GameKind::Spirits, level);
            for _ in 0..25 {
                for _ in 0..2 {
                    if !d.advantage() {
                        play(&mut d, &mut s, 3);
                    }
                }
                let attack = if d.heavy() {
                    1
                } else if d.charge == 3 {
                    2
                } else {
                    0
                };
                let hp = d.hp;
                play(&mut d, &mut s, attack);
                if attack == 1 || s.won {
                    assert_eq!(hp, d.hp);
                }
                if s.finished {
                    break;
                }
            }
            assert!(s.won && s.score > 0, "第 {level} 关");
        }
    }

    #[test]
    fn finishing_does_not_show_a_fourth_turn_after_three_strikes() {
        let mut d = Duel::new(1);
        let mut s = session(GameKind::Spirits, 1);
        for _ in 0..3 {
            play(&mut d, &mut s, 0);
        }
        assert!(s.won);
        assert_eq!(d.turn + 1, 3);
        assert!(s.status.contains("3 回合"));
    }

    #[test]
    fn blindly_attacking_loses_the_final_duel() {
        let mut d = Duel::new(10);
        let mut s = session(GameKind::Spirits, 10);
        for _ in 0..10 {
            play(&mut d, &mut s, 0);
            if s.finished {
                break;
            }
        }
        assert!(s.finished && !s.won);
    }
}
