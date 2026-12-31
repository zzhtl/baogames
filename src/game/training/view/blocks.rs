use super::*;
use crate::game::training::blocks::Blocks;

const MODEL_X: f32 = -216.;
const BUILD_X: f32 = 13.;
const PAD: Vec2 = Vec2::new(232., 4.);
const FRONT: Color = Color::srgb(0.76, 0.29, 0.12);
const SIDE: Color = Color::srgb(0.35, 0.31, 0.67);
const BLUE: Color = Color::srgb(0.12, 0.34, 0.49);
const PAPER: Color = Color::srgb(0.88, 0.95, 0.96);

fn tile(g: &Blocks, x: f32, index: usize) -> (Vec2, f32) {
    // 水平占 n 个块宽，垂直占 (n + 最大层数) 个半块高。
    let w = (198. / g.n as f32).min(396. / (g.n as f32 + g.limit() as f32));
    let (col, row) = ((index % g.n) as f32, (index / g.n) as f32);
    let y = -10. + (g.n as f32 - 1. - col - row - g.limit() as f32) * w * 0.25;
    (Vec2::new(x + (col - row) * w * 0.5, y), w)
}

// 与绘制使用同一投影。重叠时选靠前的一摞，遮住的格子可以在俯视板上操作。
pub(in crate::game::training) fn cell_at(g: &Blocks, p: Vec2) -> Option<usize> {
    let pitch = 148. / g.n as f32;
    (0..g.built.len())
        .filter(|&i| {
            let delta = (p - grid_pos(i, g.n, g.n, PAD, pitch)).abs();
            if delta.max_element() <= pitch * 0.5 - 1. {
                return true;
            }
            let (base, w) = tile(g, BUILD_X, i);
            let d = p - base;
            let edge = w * 0.25 - 0.5 * d.x.abs();
            edge >= 0. && d.y >= -edge && d.y <= edge + g.built[i] as f32 * w * 0.5
        })
        .max_by_key(|i| i / g.n + i % g.n)
}

#[derive(Component)]
pub(in crate::game) struct FallingBlock {
    end: f32,
    elapsed: f32,
}

pub(in crate::game) fn animate_blocks(
    time: Res<Time>,
    session: Res<GameSession>,
    mut pieces: Query<(&mut FallingBlock, &mut Transform)>,
) {
    if session.paused {
        return;
    }
    for (mut piece, mut transform) in &mut pieces {
        if piece.elapsed >= 0.2 {
            continue;
        }
        piece.elapsed += time.delta_secs();
        let t = (piece.elapsed / 0.2).min(1.);
        let lift = if t < 0.7 {
            14. * (1. - (t / 0.7).powi(2))
        } else {
            3. * ((t - 0.7) / 0.3 * std::f32::consts::PI).sin()
        };
        transform.translation.y = piece.end + lift;
    }
}

impl Draw<'_, '_, '_> {
    fn construction(&mut self, g: &Blocks, x: f32, board: &[u8], selected: Option<usize>) {
        // 台边的颜色与俯视操作板、投影标题一致。
        let (_, width) = tile(g, x, 0);
        let half = width * g.n as f32 * 0.5;
        let front = Vec2::new(
            x,
            -10. - g.limit() as f32 * width * 0.25 - half * 0.5 - width * 0.05,
        );
        for (sign, color) in [(-1., FRONT), (1., SIDE)] {
            let edge = Vec2::new(sign * half, half * 0.5);
            let id = self.rect(front + edge * 0.5, Vec2::new(edge.length(), 3.), color, 7.);
            self.commands.entity(id).insert(
                Transform::from_translation((front + edge * 0.5).extend(7.))
                    .with_rotation(Quat::from_rotation_z(edge.to_angle())),
            );
        }
        for (i, &height) in board.iter().enumerate() {
            let (base, w) = tile(g, x, i);
            let z = 2. + (i / g.n + i % g.n) as f32 * 0.6;
            let size = Vec2::splat(w);
            let mut floor = StoryArt::picture(&self.art.blocks.floor, size);
            if selected == Some(i) {
                floor.color = storybook::HONEY;
            }
            self.sticker(floor, base - Vec2::Y * w * 0.25, z);
            for layer in 0..height {
                let center = base + Vec2::Y * w * (layer as f32 * 0.5 + 0.25);
                let cube = self.sticker(
                    StoryArt::picture(&self.art.blocks.cubes[layer as usize], size),
                    center,
                    z + 0.1 * (layer + 1) as f32,
                );
                if selected == Some(i) && g.added == Some(i) && layer + 1 == height {
                    self.commands.entity(cube).insert(FallingBlock {
                        end: center.y,
                        elapsed: 0.,
                    });
                }
            }
            if selected == Some(i) {
                let top = base + Vec2::Y * height as f32 * w * 0.5;
                let mark = self.sticker(
                    self.art
                        .collection
                        .form(4, Vec2::new(w * 0.5, w * 0.25), INK),
                    top,
                    z + 0.5,
                );
                if g.added == Some(i) {
                    self.commands.entity(mark).insert(FallingBlock {
                        end: top.y,
                        elapsed: 0.,
                    });
                }
            }
        }
    }

    fn blueprints(&mut self, g: &Blocks) {
        for (center, name, side, matched) in [
            (Vec2::new(MODEL_X, 57.), "俯视", None, g.footprint_matches()),
            (
                Vec2::new(MODEL_X - 53., -78.),
                "正面",
                Some(false),
                g.matches_view(false),
            ),
            (
                Vec2::new(MODEL_X + 53., -78.),
                "右侧",
                Some(true),
                g.matches_view(true),
            ),
        ] {
            let ink = if matched { MINT } else { BLUE };
            let accent = match side {
                Some(false) => FRONT,
                Some(true) => SIDE,
                None => BLUE,
            };
            self.round(
                center + Vec2::Y * 60.,
                Vec2::new(85., 25.),
                if matched { MINT } else { accent },
                2.,
            );
            let label = if matched {
                format!("{name} 相符")
            } else {
                name.to_owned()
            };
            self.text(
                &label,
                center + Vec2::Y * 60.,
                15.,
                Color::WHITE,
                Anchor::CENTER,
            );
            let pitch = 90. / g.n as f32;
            for i in 0..g.model.len() {
                let pos = grid_pos(i, g.n, g.n, center, pitch);
                let active = match side {
                    None => g.model[i] > 0,
                    Some(right) => g.profile(&g.model, right, i % g.n) as usize >= g.n - i / g.n,
                };
                self.round(
                    pos,
                    Vec2::splat(pitch - 1.),
                    if active {
                        ink
                    } else {
                        Color::srgb(0.72, 0.84, 0.88)
                    },
                    2.,
                );
            }
        }
    }

    pub(super) fn blocks(&mut self, g: &Blocks, cursor: usize) {
        let total = g.model.iter().sum::<u8>();
        let used = g.built.iter().sum::<u8>();
        self.panel(Vec2::new(MODEL_X, -5.), Vec2::new(220., 305.), PAPER, BLUE);
        self.panel(Vec2::new(BUILD_X, -5.), Vec2::new(220., 305.), CARD, EDGE);
        self.panel(
            Vec2::new(PAD.x, -5.),
            Vec2::new(192., 305.),
            Color::srgb(0.89, 0.95, 0.85),
            MINT,
        );
        if g.views {
            self.blueprints(g);
        } else {
            self.text("样板", Vec2::new(MODEL_X, 119.), 21., BLUE, Anchor::CENTER);
            self.construction(g, MODEL_X, &g.model, None);
            self.text(
                &format!("共 {total} 块"),
                Vec2::new(MODEL_X, -131.),
                18.,
                BLUE,
                Anchor::CENTER,
            );
        }
        self.text(
            "我的积木",
            Vec2::new(BUILD_X, 119.),
            21.,
            INK,
            Anchor::CENTER,
        );
        self.construction(g, BUILD_X, &g.built, Some(cursor));
        self.text(
            &format!("已搭 {used} / {total} 块"),
            Vec2::new(BUILD_X, -131.),
            18.,
            if used > total { COLORS[0] } else { MINT },
            Anchor::CENTER,
        );

        self.text(
            "俯视操作板",
            Vec2::new(PAD.x, 119.),
            20.,
            MINT,
            Anchor::CENTER,
        );
        self.round(PAD - Vec2::Y * 77., Vec2::new(146., 4.), FRONT, 2.);
        self.round(PAD + Vec2::X * 77., Vec2::new(4., 146.), SIDE, 2.);
        let pitch = 148. / g.n as f32;
        for (i, &h) in g.built.iter().enumerate() {
            let pos = grid_pos(i, g.n, g.n, PAD, pitch);
            let size = Vec2::splat(pitch - 4.);
            self.round(
                pos,
                size,
                if i == cursor {
                    GOLD
                } else {
                    MINT.with_alpha(0.5)
                },
                2.,
            );
            self.round(
                pos,
                size - Vec2::splat(if i == cursor { 6. } else { 2. }),
                if i == cursor {
                    storybook::HONEY
                } else if h == 0 {
                    CARD
                } else {
                    Color::srgb(0.62, 0.87, 0.8)
                },
                2.1,
            );
            self.text(
                &h.to_string(),
                pos,
                (pitch * 0.52).min(29.),
                INK,
                Anchor::CENTER,
            );
        }
        let turn = g.built.len();
        self.button(
            "转动 90°",
            Vec2::new(PAD.x, -112.),
            Vec2::new(150., 39.),
            UiAction::Game(Action::Pick(turn)),
            cursor == turn,
        );
        let hint = if g.solved() {
            "搭好啦！积木全部就位"
        } else if cursor == turn {
            "确认转动两个底板，按上键返回格子"
        } else if used > total {
            "积木多了，选中一摞拿走多余的积木"
        } else if used == total {
            "数量够了，再对照一下各个位置的高度"
        } else if g.built[cursor] == g.limit() {
            "这格已经搭到最高了，试试旁边的格子"
        } else if g.views {
            "橙边是正面，紫边是右侧，搭对的视图会变绿"
        } else {
            "数字是每格的高度，左键放一块，右键拿一块"
        };
        self.text(hint, Vec2::new(0., -186.), 17., MINT, Anchor::CENTER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn every_tower_fits_between_heading_and_piece_counter() {
        for junior in [true, false] {
            for level in 1..=10 {
                let g = Blocks::new(junior, level, &mut StdRng::seed_from_u64(51));
                let (rear, width) = tile(&g, BUILD_X, 0);
                let (front, _) = tile(&g, BUILD_X, g.built.len() - 1);
                assert!(
                    rear.y + (g.limit() as f32 * 0.5 + 0.25) * width <= 94.,
                    "第 {level} 关顶部越界"
                );
                assert!(front.y - 0.35 * width >= -120., "第 {level} 关底部越界");
            }
        }
    }

    #[test]
    fn pick_visible_faces_front_to_back_and_reach_hidden_stacks_via_pad() {
        let mut g = Blocks::new(true, 1, &mut StdRng::seed_from_u64(51));
        for i in 0..4 {
            let (base, _) = tile(&g, BUILD_X, i);
            assert_eq!(cell_at(&g, base), Some(i));
        }
        g.built = vec![1, 0, 0, 2];
        let (base, w) = tile(&g, BUILD_X, 0);
        assert_eq!(cell_at(&g, base + Vec2::Y * (w * 0.5 - 5.)), Some(3));
        assert_eq!(cell_at(&g, grid_pos(0, 2, 2, PAD, 74.)), Some(0));
        assert_eq!(cell_at(&g, Vec2::new(MODEL_X, 0.)), None);
    }
}
