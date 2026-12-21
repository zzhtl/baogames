use super::*;
use crate::game::training::{
    activities::{FishFocus, FruitSort, Pipes, Shadows, Shells, StarTrail},
    logic::Direction,
};

const WATER: Color = Color::srgb(0.78, 0.92, 0.92);
const TEAL: Color = Color::srgb(0.16, 0.54, 0.58);
const HONEY: Color = storybook::HONEY;
const LEAF: Color = Color::srgb(0.78, 0.90, 0.67);

impl Draw<'_, '_, '_> {
    fn token(&mut self, index: usize, size: f32, pos: Vec2) {
        self.sticker(self.art.collection.token(index, size), pos, 5.0);
    }

    fn disc(&mut self, pos: Vec2, diameter: f32, color: Color, z: f32) {
        self.sticker(
            self.art
                .collection
                .form(6, Vec2::splat(diameter / 0.87), color),
            pos,
            z,
        );
    }

    fn pick(&mut self, index: usize, pos: Vec2, size: Vec2, fill: Color, edge: Color) {
        let tile = self.panel(pos, size, fill, edge);
        self.commands.entity(tile).insert(GameButton {
            bounds: Rect::from_center_size(pos, size),
            action: UiAction::Game(Action::Pick(index)),
        });
    }

    pub(super) fn star_trail(&mut self, g: &StarTrail) {
        let center = Vec2::new(-115., -10.);
        let cell = 288. / g.n as f32;
        let point = |i| grid_pos(i, g.n, g.n, center, cell);
        self.panel(center, Vec2::splat(304.), WATER, TEAL);
        for (i, &open) in g.open.iter().enumerate() {
            let pos = point(i);
            if !open {
                if i % 3 == 0 {
                    self.token(18, cell * 0.54, pos);
                }
                continue;
            }
            let used = g.path.contains(&i);
            let lit = g.hint == Some(i);
            let fill = if lit {
                HONEY
            } else if used {
                LEAF
            } else {
                CARD
            };
            self.pick(
                i,
                pos,
                Vec2::splat(cell - 4.),
                fill,
                if lit { GOLD } else { MINT },
            );
            if !used {
                if g.adjacent(i) {
                    self.disc(pos, cell * 0.79, if lit { MINT } else { LEAF }, 2.);
                }
                self.token(4, cell * 0.58, pos);
            }
        }
        for pair in g.path.windows(2) {
            let (a, b) = (point(pair[0]), point(pair[1]));
            self.rect((a + b) * 0.5, (b - a).abs() + 6., MINT, 2.2);
            self.disc(a, cell * 0.23, MINT, 2.3);
            self.disc(a, cell * 0.12, BG, 2.4);
        }
        let mut turtle = self.art.collection.token(8, cell * 0.84);
        turtle.flip_x = g.path.len() >= 2 && g.path[g.path.len() - 2] == g.head() + 1;
        self.sticker(turtle, point(g.head()), 5.0);

        let x = 171.;
        self.panel(Vec2::new(x, 35.), Vec2::new(204., 170.), CARD, EDGE);
        self.text("摘到的星星", Vec2::new(x, 92.), 19., GOLD, Anchor::CENTER);
        self.token(4, 49., Vec2::new(x - 53., 38.));
        self.text(
            &format!("{} / {}", g.path.len() - 1, g.total - 1),
            Vec2::new(x + 30., 38.),
            28.,
            INK,
            Anchor::CENTER,
        );
        let width = 154. * (g.path.len() - 1) as f32 / (g.total - 1) as f32;
        self.round(Vec2::new(x, -15.), Vec2::new(154., 12.), LEAF, 2.);
        if width > 0. {
            self.round(
                Vec2::new(x - 77. + width * 0.5, -15.),
                Vec2::new(width, 12.),
                MINT,
                2.1,
            );
        }
        let stuck = !g
            .open
            .iter()
            .enumerate()
            .any(|(i, &open)| open && g.adjacent(i) && !g.path.contains(&i));
        let tip = if g.path.len() == g.total {
            "星星收齐啦！"
        } else if stuck || g.hint.is_some_and(|i| g.path.contains(&i)) {
            "这边走不通，退一步"
        } else if g.hint.is_some() {
            "去金色格子看看"
        } else {
            "点相邻的星星"
        };
        self.text(tip, Vec2::new(x, -86.), 18., MINT, Anchor::CENTER);
        self.text(
            "也可以按方向键",
            Vec2::new(x, -119.),
            16.,
            MUTED,
            Anchor::CENTER,
        );
    }

    pub(super) fn pipes(&mut self, g: &Pipes, cursor: usize) {
        let cell = 292. / g.n as f32;
        let center = Vec2::new(0., -10.);
        let point = |at| grid_pos(at, g.n, g.n, center, cell);
        let (wet, solved) = g.flow();
        let count = wet.iter().filter(|&&w| w).count();
        let total = g.cells.iter().flatten().count();
        self.panel(center, Vec2::splat(302.), LEAF, MINT);
        for (i, &pipe) in g.cells.iter().enumerate() {
            let pos = point(i);
            let fill = if cursor == i {
                HONEY
            } else if wet[i] {
                WATER
            } else if pipe.is_some() {
                CARD
            } else {
                LEAF
            };
            self.pick(
                i,
                pos,
                Vec2::splat(cell - 3.),
                fill,
                if cursor == i { GOLD } else { EDGE },
            );
            let Some(ports) = pipe else {
                self.token(2, cell * 0.42, pos);
                continue;
            };
            self.pipe(pos, cell, &ports, wet[i]);
        }
        // 入口和出口固定，转错首尾管件时仍能看到需要接上的位置。
        self.pipe(
            point(g.start) - Vec2::X * cell,
            cell,
            &[Direction::Right],
            true,
        );
        self.pipe(
            point(g.end) + Vec2::X * cell,
            cell,
            &[Direction::Left],
            solved,
        );
        for (x, y, icon, title) in [
            (-220., point(g.start).y, 14, "水源"),
            (220., point(g.end).y, 1, "小花"),
        ] {
            let pos = Vec2::new(x, y);
            self.disc(pos, 82., if icon == 14 { WATER } else { LEAF }, 3.);
            self.token(icon, if solved { 74. } else { 63. }, pos);
            self.text(
                title,
                pos + Vec2::Y * if y > 0. { -61. } else { 61. },
                18.,
                MINT,
                Anchor::CENTER,
            );
        }
        let y = if point(g.start).y > -10. { -116. } else { 104. };
        self.text(
            &format!("通水 {count} / {total}"),
            Vec2::new(-227., y),
            19.,
            TEAL,
            Anchor::CENTER,
        );
    }

    fn pipe(&mut self, pos: Vec2, cell: f32, ports: &[Direction], wet: bool) {
        for (width, color, z) in [
            (0.39, if wet { TEAL } else { GOLD }, 2.),
            (
                0.31,
                if wet {
                    Color::srgb(0.12, 0.68, 0.92)
                } else {
                    HONEY
                },
                2.1,
            ),
            (0.10, if wet { WATER } else { BG }, 2.2),
        ] {
            for port in ports {
                let (dx, dy) = port.delta();
                let dir = Vec2::new(dx as f32, -dy as f32);
                let size = dir.abs() * 0.5 + dir.perp().abs() * width;
                self.rect(pos + dir * (cell * 0.25), size * cell, color, z);
            }
            self.disc(pos, cell * width, color, z + 0.01);
        }
    }
}

#[derive(Component)]
pub(in crate::game) struct MovingShell(usize);

fn shell_position(g: &Shells, slot: usize) -> Vec2 {
    let pitch = (554. / g.count as f32).min(160.);
    let home = grid_pos(slot, g.count, 1, Vec2::new(0., -14.), pitch);
    let progress = g.progress();
    if progress < 0. {
        return home;
    }
    if let Some(&(a, b)) = g.swaps.get(progress as usize)
        && (slot == a || slot == b)
    {
        // 两条弧线分开绕过中间的贝壳，每次交换后停一下。
        let angle = (progress.fract() / 0.88).min(1.) * std::f32::consts::PI;
        let distance = (b - a) as f32 * pitch;
        let arc = Vec2::new(distance * (1. - angle.cos()) * 0.5, 81. * angle.sin());
        return if slot == a { home + arc } else { home - arc };
    }
    home
}

// 交换时只移动精灵，避免每帧重建整块题板和文字。
pub(in crate::game) fn animate_shells(
    stage: Res<TrainingStage>,
    mut shells: Query<(&MovingShell, &mut Transform)>,
) {
    if let Challenge::Shells(g) = &stage.challenge {
        for (slot, mut transform) in &mut shells {
            transform.translation = shell_position(g, slot.0).extend(5.);
        }
    }
}

impl Draw<'_, '_, '_> {
    pub(super) fn shells(&mut self, g: &Shells, cursor: usize) {
        let watching = g.watching();
        let preview = g.progress() < 0.;
        let tip = if preview {
            "记住星星藏在哪儿"
        } else if watching {
            "眼睛跟着贝壳走"
        } else if g.found {
            "找到星星啦！"
        } else {
            "星星藏在哪个贝壳里？"
        };
        self.text(tip, Vec2::new(0., 130.), 19., MINT, Anchor::CENTER);
        self.panel(Vec2::new(0., -14.), Vec2::new(608., 239.), WATER, TEAL);
        let size = if g.count == 3 { 87. } else { 75. };
        for i in 0..g.count {
            let mut pos = shell_position(g, i);
            let open = (preview && g.start == i) || g.found && g.answer() == i;
            if !watching && !g.found {
                self.pick(
                    i,
                    pos,
                    Vec2::new(size + 25., 136.),
                    if i == cursor { CARD } else { BG },
                    if i == cursor { GOLD } else { TEAL },
                );
                if i == cursor {
                    self.text("↑", pos - Vec2::Y * 49., 24., GOLD, Anchor::CENTER);
                }
            }
            if open {
                self.token(4, 61., pos - Vec2::Y * 48.);
                pos.y += 36.;
            }
            let id = self.sticker(self.art.collection.token(7, size), pos, 5.);
            if watching && !preview {
                self.commands.entity(id).insert(MovingShell(i));
            }
        }
        let pitch = 23.;
        for i in 0..g.swaps.len() {
            self.disc(
                grid_pos(i, g.swaps.len(), 1, Vec2::new(0., -154.), pitch),
                12.,
                if g.progress() >= (i + 1) as f32 {
                    MINT
                } else {
                    HONEY
                },
                2.,
            );
        }
    }

    pub(super) fn fish_focus(&mut self, g: &FishFocus, cursor: usize) {
        let center = Vec2::new(0., 35.);
        self.panel(center, Vec2::new(610., 211.), WATER, TEAL);
        let many = g.fish.len() == 9;
        let mut bubbles = vec![(-274., 72.), (-252., 90.), (265., -40.), (247., -18.)];
        if many {
            bubbles.extend([(-237., -20.), (231., 104.), (270., 67.), (-258., -43.)]);
        }
        for (x, y) in bubbles {
            self.sticker(
                self.art.collection.form(4, Vec2::splat(15.), Color::WHITE),
                Vec2::new(x, y),
                2.,
            );
        }
        let size = if many {
            46.
        } else if g.fish.len() == 3 {
            90.
        } else {
            72.
        };
        for (i, &direction) in g.fish.iter().enumerate() {
            let pos = if many {
                center + Vec2::new((i % 3) as f32 - 1., 1. - (i / 3) as f32) * Vec2::new(153., 67.)
            } else {
                grid_pos(
                    i,
                    g.fish.len(),
                    1,
                    center,
                    (555. / g.fish.len() as f32).min(172.),
                )
            };
            if i == g.focus {
                self.disc(pos, size * 1.42, GOLD, 2.1);
                self.disc(pos, size * 1.35, HONEY, 2.2);
                self.disc(pos, size * 1.13, BG, 2.3);
            }
            let mut fish = self.art.collection.token(11, size);
            fish.flip_x = direction == Direction::Right;
            let id = self.sticker(fish, pos, 4.);
            if matches!(direction, Direction::Up | Direction::Down) {
                let angle = direction.delta().1 as f32 * std::f32::consts::FRAC_PI_2;
                self.commands.entity(id).insert(
                    Transform::from_translation(pos.extend(4.))
                        .with_rotation(Quat::from_rotation_z(angle)),
                );
            }
        }
        for (i, &d) in g.choices.iter().enumerate() {
            let pos = grid_pos(i, g.choices.len(), 1, Vec2::new(0., -120.), 124.);
            self.pick(
                i,
                pos,
                Vec2::new(104., 70.),
                if cursor == i { LEAF } else { CARD },
                if cursor == i { MINT } else { EDGE },
            );
            self.text(d.label(), pos, 40., INK, Anchor::CENTER);
        }
    }

    pub(super) fn fruit_sort(&mut self, g: &FruitSort, cursor: usize) {
        let pitch = (620. / g.baskets.len() as f32).min(135.);
        let step = (212. / g.capacity as f32).min(75.);
        let tip = if g.held.is_some() {
            "放进空篮，或放在相同的图案上"
        } else {
            "先拿最上面的一个"
        };
        self.text(tip, Vec2::new(0., 135.), 18., MINT, Anchor::CENTER);
        for (i, basket) in g.baskets.iter().enumerate() {
            let pos = grid_pos(i, g.baskets.len(), 1, Vec2::new(0., -27.), pitch);
            let height = step * g.capacity as f32;
            let held = g.held == Some(i);
            let full = basket.len() == g.capacity && basket.iter().all(|&f| f == basket[0]);
            let fill = if held {
                HONEY
            } else if full {
                LEAF
            } else if i == cursor {
                WATER
            } else {
                CARD
            };
            self.pick(
                i,
                pos,
                Vec2::new(pitch - 9., height + 27.),
                fill,
                if i == cursor { TEAL } else { EDGE },
            );
            let base = pos - Vec2::Y * (height * 0.5);
            for j in 0..g.capacity {
                let p = base + Vec2::Y * (j as f32 + 0.5) * step;
                self.disc(p, step * 0.88, BG, 2.);
                if let Some(&fruit) = basket.get(j) {
                    let lift = if held && j + 1 == basket.len() {
                        22.
                    } else {
                        0.
                    };
                    self.token(fruit, step * 0.9, p + Vec2::Y * lift);
                }
            }
            let rim = base - Vec2::Y * 6.;
            self.round(rim, Vec2::new(pitch - 8., 15.), GOLD, 3.);
            self.round(rim + Vec2::Y * 2., Vec2::new(pitch - 10., 10.), HONEY, 3.1);
            if full {
                self.text("✓", rim, 24., MINT, Anchor::CENTER);
            }
            if i == cursor {
                self.text(
                    "↓",
                    pos + Vec2::Y * (height * 0.5 + 22.),
                    24.,
                    TEAL,
                    Anchor::CENTER,
                );
            }
        }
    }

    pub(super) fn shadows(&mut self, g: &Shadows, cursor: usize, reveal: bool) {
        let center = Vec2::new(-183., -7.);
        self.panel(center, Vec2::new(253., 279.), WATER, TEAL);
        let (size, offsets): (f32, &[(f32, f32)]) = match g.targets.len() {
            1 => (151., &[(0., 0.)]),
            2 => (118., &[(-44., 12.), (44., -12.)]),
            3 => (111., &[(0., 46.), (-44., -35.), (44., -35.)]),
            _ => (104., &[(-42., 42.), (42., 42.), (-42., -42.), (42., -42.)]),
        };
        for (i, &at) in g.targets.iter().enumerate() {
            let (x, y) = offsets[i];
            let mut token = self.art.collection.token(g.tokens[at], size);
            if !reveal {
                token.color = Color::BLACK;
            }
            self.sticker(token, center + Vec2::new(x, y + 14.), 3. + i as f32 * 0.1);
        }
        let selected = g.marked.iter().filter(|&&v| v).count();
        self.text(
            &format!("已选 {selected} / {}", g.targets.len()),
            Vec2::new(-183., -121.),
            18.,
            MINT,
            Anchor::CENTER,
        );
        let cols = g.tokens.len() / 2;
        let cell = (348. / cols as f32).min(126.);
        for (i, &token) in g.tokens.iter().enumerate() {
            let pos = grid_pos(i, cols, 2, Vec2::new(137., -7.), cell);
            let edge = if i == cursor { GOLD } else { EDGE };
            self.pick(
                i,
                pos,
                Vec2::splat(cell - 7.),
                if g.marked[i] { LEAF } else { CARD },
                edge,
            );
            self.token(token, cell * 0.65, pos);
            if i == cursor {
                self.round(pos - Vec2::Y * (cell * 0.4), Vec2::new(33., 4.), GOLD, 4.);
            }
            if g.marked[i] {
                let check = pos + Vec2::splat(cell * 0.31);
                self.disc(check, 23., MINT, 5.1);
                self.text("✓", check, 16., BG, Anchor::CENTER);
            }
        }
    }
}
