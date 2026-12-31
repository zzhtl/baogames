//! 试玩只产生玩家可用的方向和按键，不传送、不改生命、计时或胜负。
use super::*;

impl Journey {
    pub(in crate::game::islands) fn play_input(&self, explore: bool) -> Controls {
        let mut c = Controls::default();
        let here = self.pos + Vec2::Y * 34.;
        let mut goal = Vec2::new(self.finish(), GROUND + 34.);
        for item in &self.loot {
            if matches!(item.loot, Loot::Lotus | Loot::Cage | Loot::Bell)
                || explore && item.loot == Loot::Chest
            {
                goal = item.at;
                break;
            }
        }
        let mut duel = false;
        if let Some(foe) = self.foes.iter().find(|f| f.marked || f.boss)
            && foe.at.x < goal.x
        {
            goal = foe.at;
            duel = true;
        }
        if self.hp <= 3
            && let Some(peach) = self
                .loot
                .iter()
                .find(|l| l.loot == Loot::Peach && l.at.x >= here.x - 28. && l.at.x < goal.x)
        {
            goal = peach.at;
            duel = false;
        }
        let delta = goal - here;
        let dir = if delta.x.abs() > 10. {
            delta.x.signum()
        } else {
            0.
        };
        c.movement.x = dir;
        let tile = self.route.map.as_bytes()[(self.pos.x / STEP).round() as usize];
        if self.pos.y < GROUND + 76.
            && duel
            && !matches!(tile, b'=' | b'~' | b'!' | b'l' | b'z' | b'w')
            && delta.x.abs() < self.reach() - 12.
            && delta.x * self.face > 0.
        {
            c.movement.x = 0.;
        }
        c.held = true;
        let mut jump = delta.x.abs() < 92. && delta.y > 40. && self.vy <= 0.;
        for (i, t) in self.route.map.bytes().enumerate() {
            let ahead = (i as f32 * STEP - here.x) * dir;
            if matches!(t, b'=' | b'~' | b'!' | b'l' | b'z' | b'w')
                && (-61.0..=91.).contains(&ahead)
                && self.pos.y < GROUND + 47.
                && self.vy <= 0.
            {
                jump = true;
            }
        }
        if duel && delta.x.abs() < 80. && self.jumps == 0 && self.pos.y < GROUND + 10. {
            jump = true;
        }
        if duel && delta.x.abs() < 80. {
            c.movement.x = dir;
        }
        c.secondary = jump && self.jumps < 2;
        if self.qi >= self.spell_cost()
            && self
                .foes
                .iter()
                .any(|f| f.at.distance(here) < 209. && f.barrier == 0)
        {
            c.direction_pressed.y = 1;
        }
        c
    }
}
