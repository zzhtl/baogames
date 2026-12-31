use super::{Controls, Foe, GROUND, Item, Journey, SfxKind, Shot, Vec2};

impl Foe {
    pub fn technique(&self) -> usize {
        // 最后一关随回合切换此前五境的招数。
        if self.boss && self.art == 4 {
            [6, 7, 5, 9, 8][self.phase as usize % 5]
        } else {
            self.art
        }
    }

    fn march(
        &mut self,
        tick: u32,
        hero: Vec2,
        shots: &mut Vec<Shot>,
        curse: &mut Option<(Vec2, u8)>,
    ) {
        let dx = hero.x - self.at.x;
        if (hero.x - self.home).abs() > 475. {
            return;
        }
        let action = self.technique();
        let flying = matches!(self.art, 5 | 7);
        let floor = GROUND + if self.boss { 61. } else { 33. };
        self.at.y = if flying {
            floor + 54. + (tick as f32 * 0.054 + self.home).sin() * 41.
        } else {
            floor
        };
        if self.dash.abs() > 0.1 {
            self.at.x += self.dash;
            self.dash *= 0.918;
        } else if self.wait > 30 {
            if flying || self.art == 9 {
                self.at.x = self.home + (tick as f32 * 0.029).sin() * 62.;
            } else if dx.abs() > 46. {
                self.at.x += dx.signum() * if self.boss { 1.95 } else { 1.14 };
            }
        }
        let range = if self.boss { 186. } else { 76. };
        self.at.x = self.at.x.clamp(self.home - range, self.home + range);
        self.wait = self.wait.saturating_sub(1);
        if self.wait == 30 {
            self.aim = hero;
        }
        if self.wait != 0 {
            return;
        }
        let raging = self.boss && self.hp * 2 <= self.max;
        let dir = (self.aim - self.at).normalize_or(Vec2::NEG_X);
        let mut fire = |velocity, water| {
            shots.push(Shot {
                pos: self.at,
                velocity,
                water,
            })
        };
        match action {
            6 => self.dash = (self.aim.x - self.at.x).signum() * if self.boss { 16. } else { 8. },
            9 => *curse = Some((self.aim, 42)),
            8 => {
                for sign in [-1., 1.] {
                    fire(Vec2::new(sign * 4.6, 0.), false);
                    if raging {
                        fire(Vec2::new(sign * 2.8, 0.), false);
                    }
                }
            }
            5 if self.boss => {
                // 翼王先俯冲，再朝锁定位置掷双羽。
                self.dash = dx.signum() * 12.;
                for angle in [-0.2, 0.2] {
                    fire(Vec2::from_angle(angle).rotate(dir) * 4.1, false);
                }
            }
            7 | 5 => {
                let spread = if raging {
                    2
                } else if self.boss || action == 7 {
                    1
                } else {
                    0
                };
                for i in -spread..=spread {
                    fire(
                        Vec2::from_angle(i as f32 * 0.33).rotate(dir) * 3.6,
                        action == 7,
                    );
                }
            }
            _ => self.dash = dx.signum() * 5.,
        }
        self.phase = self.phase.wrapping_add(1);
        self.wait = if raging {
            65
        } else if self.boss {
            91
        } else {
            121
        };
    }
}

impl Journey {
    pub fn reach(&self) -> f32 {
        if self.has(Item::Staff) { 164. } else { 109. }
    }
    pub fn spell_cost(&self) -> u8 {
        if self.has(Item::Bell) { 3 } else { 5 }
    }
    pub fn companion(&self) -> bool {
        self.twin > 0 || self.has(Item::Twin)
    }

    pub fn hit(&mut self, cause: &str) {
        self.hurt = 79;
        if self.shield > 0 {
            self.shield -= 1;
            self.tell("护盾挡下了这一击");
            return;
        }
        self.hp = self.hp.saturating_sub(1);
        self.damage += 1;
        if self.hp == 0 && self.has(Item::Gourd) && !self.reborn {
            self.reborn = true;
            self.hp = 3;
            self.tell("紫金葫芦 · 起死回生！");
        } else {
            self.tell(cause);
        }
    }

    pub(super) fn combat(&mut self, c: Controls, score: &mut u32) -> Option<SfxKind> {
        let mut sound = None;
        self.swing = self.swing.saturating_sub(1);
        self.combo_left = self.combo_left.saturating_sub(1);
        let here = self.pos + Vec2::Y * 34.;
        let cast = c.direction_pressed.y > 0 && self.qi >= self.spell_cost();
        if cast {
            self.qi -= self.spell_cost();
            self.spell = 25;
            self.shots.clear();
            self.curse = None;
            self.frozen = self.frozen.max(if self.has(Item::Bell) { 154 } else { 77 });
            sound = Some(SfxKind::ExplosionBig);
        } else if c.direction_pressed.y > 0 {
            self.tell("法力不足，打妖或拾取任务物品蓄力");
        }
        let attack = (c.held || c.primary) && self.swing == 0;
        if attack {
            self.combo = if self.combo_left == 0 {
                1
            } else {
                self.combo % 3 + 1
            };
            self.combo_left = 38;
            self.swing = if self.has(Item::Bracer) { 10 } else { 16 };
            if self.has(Item::Fan) {
                self.shots.retain(|s| s.pos.distance(here) > 200.);
            }
            sound.get_or_insert(SfxKind::Shoot);
        }
        let reach = self.reach();
        let extra = u8::from(self.has(Item::Spear));
        let lotus = self.has(Item::Lotus) && self.combo == 3;
        let double = self.companion() && self.ticks.is_multiple_of(60);
        let money = if self.has(Item::Purse) { 60 } else { 30 };
        let mut hurt = None;
        for f in &mut self.foes {
            f.flash = f.flash.saturating_sub(1);
            if f.barrier > 0 {
                f.barrier -= 1;
                if f.barrier == 0 {
                    f.wait = 31;
                    f.dash = 0.;
                }
                continue;
            }
            if self.frozen == 0 && (f.boss || f.flash == 0) {
                f.march(self.ticks, here, &mut self.shots, &mut self.curse);
            }
            let d = f.at - here;
            let strike = attack
                && ((d.y.abs() < if f.boss { 91. } else { 68. }
                    && (-31.0..=reach).contains(&(d.x * self.face)))
                    || lotus && d.length() < 174.);
            // 下落踩中妖怪头顶会弹起，留一次空中变向的机会。
            let stomp = self.vy < 0.
                && d.x.abs() < if f.boss { 54. } else { 36. }
                && (-93.0..=-48.).contains(&d.y);
            let mut power = if strike {
                1 + extra + u8::from(self.combo == 3)
            } else {
                0
            };
            if stomp {
                self.vy = 8.8;
                self.jumps = 1;
                power += 2;
                self.qi = (self.qi + 1).min(5);
                *score += 35;
            }
            if double && d.length() < 240. {
                power += 2;
            }
            if cast && d.length() < 327. {
                power += 5;
            }
            if power > 0 {
                f.hp = f.hp.saturating_sub(power);
                if f.boss && !f.enraged && f.hp * 2 <= f.max {
                    f.hp = f.max / 2;
                    f.enraged = true;
                    f.barrier = 60;
                    self.frozen = 0;
                    self.shots.clear();
                    self.curse = None;
                    self.notice = Some(("首领变招！金罩消退再出手".into(), 74));
                }
                f.flash = 9;
                if f.boss && strike && self.combo == 3 {
                    f.at.x = (f.at.x + self.face * 41.).clamp(f.home - 186., f.home + 186.);
                }
                if !f.boss && strike {
                    f.at.x = (f.at.x + self.face * 22.).clamp(f.home - 75., f.home + 75.);
                    f.dash = 0.;
                }
                self.impact = Some((f.at, if f.hp == 0 { 20 } else { 11 }));
                if strike {
                    self.qi = (self.qi + 1).min(5);
                }
                if !cast {
                    sound = Some(if f.hp == 0 {
                        SfxKind::Explosion
                    } else {
                        SfxKind::Hit
                    });
                }
                if f.hp == 0 {
                    if f.boss || f.marked {
                        self.collected += 1;
                    }
                    self.coins += money;
                    *score += if f.boss { 1000 } else { 130 };
                    continue;
                }
            }
            if self.frozen == 0 && d.length() < if f.boss { 66. } else { 44. } {
                hurt = Some("妖怪近身，试试跳到背后反击");
            }
        }
        self.foes.retain(|f| f.hp > 0);
        let pearl = self.has(Item::Pearl);
        if self.frozen == 0 {
            if let Some((p, t)) = &mut self.curse {
                *t -= 1;
                if *t == 0 {
                    if p.distance(here) < 81. {
                        hurt = Some("看准红圈，及时离开落咒处");
                    }
                    self.impact = Some((*p, 20));
                    self.curse = None;
                }
            }
            self.shots.retain_mut(|s| {
                s.pos += s.velocity;
                let delta = s.pos - here;
                if s.water
                    && attack
                    && (0.0..=reach).contains(&(delta.x * self.face))
                    && delta.y.abs() < 49.
                {
                    self.qi = (self.qi + 1).min(5);
                    self.impact = Some((s.pos, 14));
                    *score += 45;
                    sound = Some(SfxKind::Match);
                    return false;
                }
                if delta.length() < 36. {
                    if !s.water || !pearl {
                        hurt = Some("跳过妖弹，或用芭蕉扇吹散");
                    }
                    false
                } else {
                    s.pos.distance(here) < 540.
                }
            });
        }
        if let Some(cause) = hurt
            && self.hurt == 0
        {
            self.hit(cause);
            return Some(SfxKind::Deny);
        }
        sound
    }
}
