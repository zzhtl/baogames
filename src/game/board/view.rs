use super::{
    BoardStage, PROMOTIONS, chess, go,
    halma::{HEX, Halma},
    junqi, lesson,
    rules::*,
};
use crate::common::render::{UiFont, pixel_font};
use crate::common::settings::{InputAction, InputBindings, PlayerSlot};
use crate::game::model::{BoardMode, GameEntity, GoSize};
use crate::game::storybook::{self, StoryArt};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use bevy::text::TextBounds;
use cozy_chess::Piece;

const PAPER: Color = Color::srgb(0.91, 0.79, 0.58);
const WOOD: Color = Color::srgb(0.80, 0.64, 0.42);
const LINE: Color = Color::srgb(0.37, 0.27, 0.19);
const DARK: Color = Color::srgb(0.12, 0.16, 0.18);
const IVORY: Color = Color::srgb(1.0, 0.97, 0.86);
const RED: Color = Color::srgb(0.74, 0.22, 0.15);
const BLUE: Color = Color::srgb(0.14, 0.37, 0.55);
const JADE: Color = storybook::PINE;
const GOLD: Color = storybook::HONEY;
const FELT: Color = Color::srgb(0.21, 0.43, 0.38);
const AMBER_INK: Color = Color::srgb(0.55, 0.28, 0.065);
const MUTED: Color = storybook::MUTED;
const CENTER: Vec2 = Vec2::new(-119.0, 0.0);

#[derive(Resource)]
pub(in crate::game) struct BoardArt {
    disc: Handle<Image>,
    ring: Handle<Image>,
    marbles: [Handle<Image>; 4],
    star: Handle<Image>,
}
impl FromWorld for BoardArt {
    fn from_world(world: &mut World) -> Self {
        let mut circle = |ring: bool| {
            let mut img = Image::new_fill(
                Extent3d {
                    width: 64,
                    height: 64,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                &[255, 255, 255, 0],
                TextureFormat::Rgba8UnormSrgb,
                default(),
            );
            if let Some(bytes) = img.data.as_mut() {
                for (i, rgba) in bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let r = Vec2::new((i % 64) as f32 - 31.5, (i / 64) as f32 - 31.5).length();
                    let edge = (31.5 - r).clamp(0.0, 1.0);
                    rgba[3] = (255.0
                        * edge
                        * if ring {
                            (r - 26.5).clamp(0.0, 1.0)
                        } else {
                            1.0
                        }) as u8;
                }
            }
            img.sampler = ImageSampler::linear();
            world.resource_mut::<Assets<Image>>().add(img)
        };
        let disc = circle(false);
        let ring = circle(true);
        let mut add = |pixels: image::RgbaImage| {
            let mut image = Image::from_dynamic(pixels.into(), true, default());
            image.sampler = ImageSampler::linear();
            world.resource_mut::<Assets<Image>>().add(image)
        };
        let marbles = [
            ([52_u8, 66, 73], false),
            ([250, 245, 224], false),
            ([224, 85, 62], true),
            ([54, 147, 176], true),
        ]
        .map(|(pigment, glossy)| {
            add(image::RgbaImage::from_fn(80, 80, |x, y| {
                let u = (x as f32 + 0.5) / 39.5 - 1.0;
                let v = (y as f32 + 0.5) / 39.5 - 1.0;
                let r = (u * u + v * v).sqrt();
                let z = (1.0 - r * r).max(0.0).sqrt();
                let light = (-0.45 * u - 0.56 * v + 0.70 * z).max(0.0);
                let spec = (-0.32 * u - 0.38 * v + 0.867 * z).clamp(0.0, 1.0).powi(25);
                let (ambient, diffuse, shine) = if glossy {
                    (0.54, 0.49, 82.0)
                } else {
                    (0.70, 0.33, 38.0)
                };
                let rgb = pigment.map(|c| {
                    (f32::from(c) * (ambient + diffuse * light) + spec * shine).min(255.0) as u8
                });
                image::Rgba([
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    ((1.0 - r) * 39.5).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
                ])
            }))
        });
        let star = add(image::RgbaImage::from_fn(340, 380, |x, y| {
            let u = ((x as f32 + 0.5) / 170.0 - 1.0).abs();
            let v = (y as f32 + 0.5) / 190.0 - 1.0;
            let up = ((1.0 - v) / 1.5 - u).min(v + 0.5);
            let down = ((1.0 + v) / 1.5 - u).min(0.5 - v);
            image::Rgba([
                255,
                255,
                255,
                (up.max(down) * 166.0).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8,
            ])
        }));
        Self {
            disc,
            ring,
            marbles,
            star,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Command {
    Back,
    Reset,
    Hint,
    Previous,
    Next,
    Pass,
    ConfirmGo,
    ResumeGo,
    Promote(Piece),
}
#[derive(Component)]
pub(in crate::game) struct Button {
    pub(super) bounds: Rect,
    pub(super) cmd: Command,
}
#[derive(Component)]
pub(in crate::game) struct BoardVisual;

fn spacing(pos: &Position) -> Vec2 {
    match pos.game {
        Game::Halma(_) => Vec2::new(13.0, 22.5),
        Game::Junqi(_) => Vec2::new(67.0, 32.0),
        Game::Xiangqi(_) => Vec2::new(43.0, 37.0),
        Game::Go(ref g) => Vec2::splat(344.0 / f32::from(g.size.lines() - 1)),
        _ => Vec2::splat(46.0),
    }
}
pub(super) fn center(pos: &Position, p: Pos) -> Vec2 {
    let (w, h) = pos.dimensions();
    CENTER
        + Vec2::new(
            p.0 as f32 - (w - 1) as f32 * 0.5,
            (h - 1) as f32 * 0.5 - p.1 as f32,
        ) * spacing(pos)
}
pub(super) fn cell_at(pos: &Position, world: Vec2) -> Option<Pos> {
    let (w, h) = pos.dimensions();
    let delta = (world - CENTER) / spacing(pos);
    let p = Pos(
        (delta.x + (w - 1) as f32 * 0.5).round() as i8,
        ((h - 1) as f32 * 0.5 - delta.y).round() as i8,
    );
    if matches!(pos.game, Game::Halma(_)) {
        return [p, p.offset(-1, 0), p.offset(1, 0)]
            .into_iter()
            .filter(|&q| pos.valid(q))
            .min_by(|&a, &b| {
                center(pos, a)
                    .distance_squared(world)
                    .total_cmp(&center(pos, b).distance_squared(world))
            })
            .filter(|&q| center(pos, q).distance(world) <= 13.0);
    }
    pos.valid(p).then_some(p)
}

struct Draw<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    font: &'a UiFont,
    art: &'a BoardArt,
    story: &'a StoryArt,
}
impl Draw<'_, '_, '_> {
    fn sprite(&mut self, sprite: Sprite, at: Vec2, z: f32) -> Entity {
        self.commands
            .spawn((
                sprite,
                Transform::from_translation(at.extend(z)),
                GameEntity,
                BoardVisual,
            ))
            .id()
    }
    fn rect(&mut self, at: Vec2, size: Vec2, color: Color, z: f32) -> Entity {
        self.sprite(Sprite::from_color(color, size), at, z)
    }
    fn round(&mut self, at: Vec2, size: Vec2, color: Color, z: f32) -> Entity {
        self.sprite(self.story.rounded(size, color), at, z)
    }
    fn marble(&mut self, at: Vec2, size: f32, index: usize) {
        self.circle(
            at + Vec2::new(0.7, -1.25),
            size + 0.8,
            Color::srgba(0.19, 0.12, 0.075, 0.68),
            4.8,
            false,
        );
        self.sprite(
            StoryArt::picture(&self.art.marbles[index], Vec2::splat(size)),
            at,
            5.0,
        );
    }
    fn move_dot(&mut self, at: Vec2) {
        self.circle(at, 11.0, IVORY, 6.0, false);
        self.circle(at, 7.0, BLUE, 6.05, false);
    }
    fn piece(&mut self, pos: &Position, p: Pos, (side, label): (Side, &str), at: Vec2, size: f32) {
        match &pos.game {
            Game::Chess(g) => {
                if let Some(role) = g.role(p) {
                    self.sprite(
                        self.story.chessman(role, side == Side::First, size * 1.22),
                        at,
                        5.0,
                    );
                }
            }
            Game::Xiangqi(_) => {
                let ink = if side == Side::First { RED } else { DARK };
                self.circle(at - Vec2::Y * 1.8, size + 1.4, LINE, 4.8, false);
                self.circle(at, size, Color::srgb(0.97, 0.84, 0.60), 5.0, false);
                self.circle(at, size - 2.4, ink, 5.1, true);
                self.txt(label, at, size * 0.65, ink, Anchor::CENTER);
            }
            Game::Junqi(_) => {
                let ink = if side == Side::First { RED } else { BLUE };
                self.round(
                    at - Vec2::Y * 1.0,
                    Vec2::new(size * 1.82, size + 1.4),
                    LINE,
                    4.8,
                );
                self.round(at, Vec2::new(size * 1.76, size), ink, 5.0);
                self.txt(label, at, size * 0.59, IVORY, Anchor::CENTER);
            }
            Game::Halma(_) => self.marble(at, size, if side == Side::First { 2 } else { 3 }),
            Game::Go(_) | Game::Reversi(_) => {
                self.marble(at, size, if side == Side::First { 0 } else { 1 })
            }
        }
    }
    fn circle(&mut self, at: Vec2, size: f32, color: Color, z: f32, ring: bool) -> Entity {
        let image = if ring { &self.art.ring } else { &self.art.disc };
        self.sprite(
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::splat(size)),
                color,
                ..default()
            },
            at,
            z,
        )
    }
    fn line(&mut self, a: Vec2, b: Vec2, width: f32, color: Color, z: f32) {
        let v = b - a;
        self.commands.spawn((
            Sprite::from_color(color, Vec2::new(v.length(), width)),
            Transform::from_translation(((a + b) * 0.5).extend(z))
                .with_rotation(Quat::from_rotation_z(v.y.atan2(v.x))),
            GameEntity,
            BoardVisual,
        ));
    }
    fn txt(&mut self, s: &str, at: Vec2, size: f32, color: Color, anchor: Anchor) -> Entity {
        self.commands
            .spawn((
                Text2d::new(s),
                pixel_font(self.font, size),
                TextColor(color),
                anchor,
                Transform::from_translation(at.extend(12.0)),
                GameEntity,
                BoardVisual,
            ))
            .id()
    }
    fn left(&mut self, s: &str, x: f32, y: f32, size: f32, color: Color) {
        self.txt(s, Vec2::new(x, y), size, color, Anchor::CENTER_LEFT);
    }
    fn para(&mut self, s: &str, y: f32, size: f32, color: Color) {
        let id = self.txt(s, Vec2::new(119.0, y), size, color, Anchor::TOP_LEFT);
        self.commands.entity(id).insert(TextBounds {
            width: Some(214.0),
            height: None,
        });
    }
    fn button(&mut self, s: &str, at: Vec2, size: Vec2, cmd: Command, active: bool) {
        let edge = if active {
            storybook::INK
        } else {
            Color::srgb(0.64, 0.54, 0.38)
        };
        self.round(at + Vec2::new(0.0, -1.6), size, edge, 4.0);
        let id = self.round(
            at,
            size - Vec2::splat(1.5),
            if active {
                JADE
            } else {
                Color::srgb(0.94, 0.87, 0.70)
            },
            4.1,
        );
        self.commands.entity(id).insert(Button {
            bounds: Rect::from_center_size(at, size),
            cmd,
        });
        self.txt(
            s,
            at,
            16.0,
            if active {
                storybook::CREAM
            } else {
                storybook::INK
            },
            Anchor::CENTER,
        );
    }
}
fn board(d: &mut Draw, pos: &Position) {
    let at = |p| center(pos, p);
    let size = Vec2::new(411.0, 391.0);
    d.round(
        CENTER + Vec2::new(0.0, -3.0),
        size + Vec2::splat(9.0),
        Color::srgb(0.40, 0.27, 0.16),
        1.0,
    );
    d.round(
        CENTER,
        size + Vec2::splat(6.0),
        Color::srgb(0.90, 0.69, 0.40),
        1.1,
    );
    d.round(CENTER, size, storybook::EDGE, 1.2);
    if matches!(pos.game, Game::Halma(_) | Game::Reversi(_)) {
        d.round(CENTER, size - Vec2::splat(4.0), FELT, 1.3);
    } else {
        d.sprite(
            StoryArt::picture(&d.story.wood, size - Vec2::splat(5.0)),
            CENTER,
            1.3,
        );
    }
    let (w, h) = pos.dimensions();
    match pos.game {
        Game::Chess(_) | Game::Reversi(_) => {
            let chess = matches!(pos.game, Game::Chess(_));
            d.rect(
                CENTER,
                Vec2::splat(370.0),
                if chess { LINE } else { DARK },
                1.9,
            );
            for p in points(w, h) {
                let color = match (chess, (p.0 + p.1) % 2 == 0) {
                    (true, true) => Color::srgb(0.98, 0.89, 0.70),
                    (true, false) => Color::srgb(0.48, 0.66, 0.56),
                    (false, true) => Color::srgb(0.33, 0.60, 0.48),
                    (false, false) => Color::srgb(0.30, 0.56, 0.44),
                };
                d.rect(
                    at(p),
                    Vec2::splat(if chess { 46.0 } else { 44.8 }),
                    color,
                    2.0,
                );
            }
        }
        Game::Go(_) | Game::Xiangqi(_) => {
            let xq = matches!(pos.game, Game::Xiangqi(_));
            for y in 0..h {
                d.line(at(Pos(0, y)), at(Pos(w - 1, y)), 1.4, LINE, 2.0);
            }
            for x in 0..w {
                if xq && x > 0 && x < w - 1 {
                    d.line(at(Pos(x, 0)), at(Pos(x, 4)), 1.4, LINE, 2.0);
                    d.line(at(Pos(x, 5)), at(Pos(x, h - 1)), 1.4, LINE, 2.0);
                } else {
                    d.line(at(Pos(x, 0)), at(Pos(x, h - 1)), 1.4, LINE, 2.0);
                }
            }
            if xq {
                d.rect(
                    CENTER,
                    Vec2::new(342.0, 34.0),
                    Color::srgba(0.28, 0.59, 0.60, 0.17),
                    1.8,
                );
                for y in [0, 7] {
                    d.line(at(Pos(3, y)), at(Pos(5, y + 2)), 1.3, LINE, 2.0);
                    d.line(at(Pos(5, y)), at(Pos(3, y + 2)), 1.3, LINE, 2.0);
                }
                d.txt(
                    "楚  河                 汉  界",
                    CENTER,
                    15.0,
                    LINE,
                    Anchor::CENTER,
                );
            } else if let Game::Go(g) = &pos.game {
                for &p in go::stars(g.size) {
                    d.circle(
                        at(p),
                        if g.size == GoSize::Nine { 7.0 } else { 4.6 },
                        LINE,
                        2.1,
                        false,
                    );
                }
                if g.size == GoSize::Nineteen {
                    for i in 0..w {
                        d.txt(
                            &go_file(i).to_string(),
                            at(Pos(i, h - 1)) - Vec2::Y * 14.0,
                            10.5,
                            LINE,
                            Anchor::CENTER,
                        );
                        d.txt(
                            &(h - i).to_string(),
                            at(Pos(0, i)) - Vec2::X * 15.0,
                            10.5,
                            LINE,
                            Anchor::CENTER,
                        );
                    }
                }
            }
        }
        Game::Junqi(_) => {
            for a in points(w, h) {
                for (dx, dy) in [(1, 0), (0, 1), (-1, 1), (1, 1)] {
                    let b = a.offset(dx, dy);
                    if junqi::road(a, b) {
                        d.line(
                            at(a),
                            at(b),
                            if junqi::rail(a, b) { 4.2 } else { 1.4 },
                            LINE,
                            2.0,
                        );
                        if junqi::rail(a, b) {
                            d.line(at(a), at(b), 1.15, PAPER, 2.04);
                            let mid = (at(a) + at(b)) * 0.5;
                            let tie = (at(b) - at(a)).normalize().perp() * 3.1;
                            d.line(mid - tie, mid + tie, 1.8, LINE, 2.06);
                        }
                    }
                }
                if junqi::camp(a) {
                    d.circle(at(a), 24.0, LINE, 2.2, true);
                } else if junqi::base(a) {
                    d.rect(at(a), Vec2::new(50.0, 23.0), WOOD, 2.1);
                } else {
                    d.circle(at(a), 5.0, LINE, 2.1, false);
                }
            }
        }
        Game::Halma(_) => {
            for (offset, size, color, z) in [
                (-1.7, Vec2::new(339.0, 385.0), storybook::INK, 1.65),
                (0.0, Vec2::new(336.0, 382.0), PAPER, 1.7),
            ] {
                d.sprite(
                    Sprite {
                        color,
                        ..StoryArt::picture(&d.art.star, size)
                    },
                    CENTER + Vec2::Y * offset,
                    z,
                );
            }
            for p in points(w, h).filter(|&p| Halma::valid(p)) {
                for (dx, dy) in [HEX[0], HEX[2], HEX[3]] {
                    let q = p.offset(dx, dy);
                    if Halma::valid(q) {
                        d.line(at(p), at(q), 1.1, Color::srgb(0.60, 0.47, 0.31), 2.0);
                    }
                }
                d.circle(
                    at(p),
                    17.0,
                    if p.1 < 4 {
                        Color::srgb(0.30, 0.59, 0.70)
                    } else if p.1 > 12 {
                        Color::srgb(0.81, 0.42, 0.32)
                    } else {
                        PAPER
                    },
                    2.2,
                    false,
                );
                d.circle(at(p), 13.0, LINE, 2.25, false);
                d.circle(
                    at(p) - Vec2::Y * 0.55,
                    9.4,
                    Color::srgb(0.38, 0.36, 0.28),
                    2.3,
                    false,
                );
            }
        }
    }
}
fn go_file(x: i8) -> char {
    b"ABCDEFGHJKLMNOPQRST"[x as usize] as char
}

fn pieces(d: &mut Draw, s: &BoardStage, count: Option<&go::Count>) {
    let (w, h) = s.pos.dimensions();
    let size = match s.pos.game {
        Game::Halma(_) => 21.0,
        Game::Junqi(_) => 27.0,
        Game::Xiangqi(_) => 32.5,
        Game::Go(ref g) if g.size == GoSize::Nineteen => spacing(&s.pos).x * 0.91,
        _ => 36.0,
    };
    for p in points(w, h).filter(|&p| s.pos.valid(p)) {
        let at = center(&s.pos, p);
        let piece = s.pos.piece(p);
        if let Some(unit) = piece {
            d.piece(&s.pos, p, unit, at, size);
        }
        if let Some(count) = count {
            if piece.is_none()
                && let Some(owner) = count.owner(p)
            {
                d.rect(at, Vec2::splat(size * 0.32), LINE, 6.0);
                d.rect(
                    at,
                    Vec2::splat(size * 0.32 - 1.2),
                    if owner == Side::First { DARK } else { IVORY },
                    6.1,
                );
            }
            if let Game::Go(g) = &s.pos.game
                && g.marked(p)
            {
                let arm = size * 0.25;
                for dx in [arm, -arm] {
                    let v = Vec2::new(dx, arm);
                    d.line(at - v, at + v, 2.4, Color::srgb(1.0, 0.42, 0.24), 6.2);
                }
            }
        }
        let can_move = !s.auto_turn()
            && s.result.is_none()
            && s.promotion.is_none()
            && s.lesson.as_ref().is_none_or(|l| !l.solved)
            && (s.selected.is_some() || matches!(s.pos.game, Game::Reversi(_)))
            && s.moves
                .iter()
                .any(|m| m.from() == s.selected && m.to() == Some(p));
        if can_move {
            if piece.is_some() {
                d.circle(at, size + 6.0, LINE, 6.0, true);
                d.circle(at, size + 4.0, GOLD, 6.05, true);
            } else {
                d.move_dot(at);
            }
        }
        if s.guided_point() == Some(p) {
            d.circle(at, size + 7.5, AMBER_INK, 6.25, true);
            let ring = d.circle(at, size + 7.0, GOLD, 6.3, true);
            d.commands.entity(ring).insert(GuideRing);
        } else if s.selected == Some(p) {
            d.circle(at, size + 6.0, BLUE, 6.2, true);
        } else if s.last.and_then(Play::to) == Some(p) {
            if matches!(s.pos.game, Game::Go(_))
                && let Some((side, _)) = piece
            {
                d.circle(
                    at,
                    size * 0.30,
                    if side == Side::First { IVORY } else { DARK },
                    6.1,
                    false,
                );
            } else {
                d.circle(at, size + 5.0, JADE, 6.1, true);
            }
        }
        if s.cursor == p
            && !s.auto_turn()
            && s.result.is_none()
            && s.lesson.as_ref().is_none_or(|l| !l.solved)
        {
            let v = size * 0.56;
            for (dx, dy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let corner = at + Vec2::new(dx, dy) * v;
                d.line(corner, corner - Vec2::new(dx * 6.0, 0.0), 2.3, BLUE, 7.0);
                d.line(corner, corner - Vec2::new(0.0, dy * 6.0), 2.3, BLUE, 7.0);
            }
        }
    }
}
fn sidebar(d: &mut Draw, s: &BoardStage, count: Option<&go::Count>) {
    let x = 119.0;
    d.round(
        Vec2::new(225.0, 168.0),
        Vec2::new(219.0, 37.0),
        Color::srgb(0.88, 0.92, 0.78),
        2.3,
    );
    if s.lesson.is_some() {
        d.sprite(
            StoryArt::picture(&d.story.guide, Vec2::splat(49.0)),
            Vec2::new(309.0, 170.0),
            3.0,
        );
    } else if s.result.is_none() && s.go_reviewer().is_none() {
        let chip = match (&s.pos.game, s.pos.turn) {
            (Game::Go(_) | Game::Reversi(_), Side::First)
            | (Game::Chess(_), Side::Second)
            | (Game::Xiangqi(_), Side::Second) => 0,
            (Game::Go(_) | Game::Reversi(_), Side::Second) | (Game::Chess(_), Side::First) => 1,
            (_, Side::First) => 2,
            _ => 3,
        };
        d.marble(Vec2::new(313.0, 129.0), 22.0, chip);
    }

    let button = |d: &mut Draw, label: &str, y: f32, cmd, active| {
        d.button(
            label,
            Vec2::new(226.0, y),
            Vec2::new(214.0, 36.0),
            cmd,
            active,
        )
    };
    if let Some(l) = &s.lesson {
        d.left(
            &format!("第 {} / {} 课", l.number + 1, lesson::COUNT),
            x,
            169.0,
            15.0,
            JADE,
        );
        d.left(l.card.title, x, 134.0, 23.0, storybook::INK);
        d.para(
            if l.solved {
                l.card.success
            } else if s.message.is_empty() {
                l.card.prompt
            } else {
                &s.message
            },
            107.0,
            18.0,
            if l.solved { AMBER_INK } else { storybook::INK },
        );
        for i in 0..lesson::COUNT {
            let on = i < l.number || (l.solved && i == l.number);
            d.txt(
                if on { "★" } else { "☆" },
                Vec2::new(137.0 + i as f32 * 37.0, -18.0),
                26.0,
                if on { GOLD } else { MUTED },
                Anchor::CENTER,
            );
        }
        if l.solved {
            button(
                d,
                if l.number + 1 == lesson::COUNT {
                    if matches!(s.pos.game, Game::Go(_)) {
                        "和简单电脑下九路"
                    } else {
                        "和简单电脑下棋"
                    }
                } else {
                    "下一课  ›"
                },
                -70.0,
                Command::Next,
                true,
            );
        } else {
            button(d, "给我提示", -70.0, Command::Hint, false);
        }
        if l.number > 0 {
            button(d, "‹  上一课", -123.0, Command::Previous, false);
        }
        return;
    }
    if let (Some(count), Some(reviewer)) = (count, s.go_reviewer()) {
        d.left("双方已停着", x, 169.0, 15.0, JADE);
        let title = if s.mode == BoardMode::Local {
            format!("{}核对死活", s.side_name(reviewer))
        } else {
            "核对死活".into()
        };
        d.left(&title, x, 129.0, 23.0, storybook::INK);
        d.para(
            if s.message.is_empty() {
                "点整块棋标为死棋，再点可撤销。小方块表示归属。"
            } else {
                &s.message
            },
            94.0,
            16.5,
            MUTED,
        );
        d.para(&go_score_text(count), 15.0, 16.0, storybook::INK);
        button(d, "确认数子", -102.0, Command::ConfirmGo, true);
        button(d, "继续行棋", -155.0, Command::ResumeGo, false);
        return;
    }
    if let Some(outcome) = s.result {
        let title = match outcome {
            Outcome::Win(side) => format!("{}获胜", s.side_name(side)),
            Outcome::Draw => "和棋".into(),
        };
        d.left("本局结束", x, 169.0, 15.0, JADE);
        d.left(&title, x, 121.0, 30.0, AMBER_INK);
        let detail = match &s.pos.game {
            Game::Go(_) => go_score_text(count.expect("围棋终局已有数子结果")),
            Game::Reversi(g) => {
                let [a, b] = g.counts();
                format!("黑棋 {a} 颗 · 白棋 {b} 颗")
            }
            _ => format!("共走了 {} 手", s.ply),
        };
        d.para(&detail, 78.0, 17.0, storybook::INK);
        button(d, "再来一盘", -70.0, Command::Reset, true);
        return;
    }
    let mut move_number = format!("第 {} 手", s.ply + 1);
    if let (Game::Go(g), Some(Play::Place(p))) = (&s.pos.game, s.last) {
        move_number.push_str(&format!(
            "  ·  上手 {}{}",
            go_file(p.0),
            g.size.lines() - p.1
        ));
    }
    d.left(&move_number, x, 169.0, 15.0, JADE);
    d.left(
        &format!(
            "{}{}",
            s.side_name(s.pos.turn),
            if s.auto_turn() {
                "思考中…"
            } else {
                "走棋"
            }
        ),
        x,
        129.0,
        25.0,
        storybook::INK,
    );
    if let Some((_, _, idx)) = s.promotion {
        d.para("兵到底线啦！选一颗棋子升变。", 91.0, 18.0, storybook::INK);
        for (i, p) in PROMOTIONS.iter().copied().enumerate() {
            d.button(
                chess::name(p),
                Vec2::new(141.0 + (i % 2) as f32 * 108.0, 4.0 - (i / 2) as f32 * 45.0),
                Vec2::new(46.0, 36.0),
                Command::Promote(p),
                i == idx,
            );
        }
        return;
    }
    let instruction = match s.pos.game {
        Game::Go(_) => "围住最后一口气就能提子。双方连续停一手后核对死活，按中国数子法计胜负。",
        Game::Reversi(_) => "夹住对方就能翻子，横竖斜都可以。守住四角，最后比谁的棋多。",
        Game::Xiangqi(_) => "红方先走。先选己方棋子，再选带标记的落点。将住黑将就能取胜。",
        Game::Chess(_) => "白方先走。点一颗棋，再点它能到的位置。困住被将军的王就赢了。",
        Game::Junqi(_) => "明棋对弈。沿线移动，大吃小。工兵能在铁路拐弯，进入敌营取到军旗就赢。",
        Game::Halma(_) => "把十颗珠子送进对面角落。可以走一步，也可以借珠子连续跳，直接点终点。",
    };
    d.para(instruction, 93.0, 16.5, MUTED);
    match &s.pos.game {
        Game::Go(g) => {
            let [black, white] = g.captures;
            stone_counts(d, "提子", black, white);
        }
        Game::Reversi(g) => {
            let [black, white] = g.counts();
            stone_counts(d, "盘面", black as u32, white as u32);
        }
        _ if !s.auto_turn() && s.message.is_empty() && !s.pos.in_check() => {
            if let Some(from) = s.moves.iter().find_map(|m| m.from())
                && let Some(unit) = s.pos.piece(from)
            {
                let a = Vec2::new(159.0, -106.0);
                let b = Vec2::new(289.0, -106.0);
                d.round(
                    Vec2::new(225.0, -119.0),
                    Vec2::new(208.0, 77.0),
                    Color::srgb(0.93, 0.92, 0.79),
                    2.0,
                );
                d.piece(&s.pos, from, unit, a, 26.0);
                d.txt("→", Vec2::new(225.0, -105.0), 22.0, MUTED, Anchor::CENTER);
                d.move_dot(b);
                d.txt(
                    "选一颗棋",
                    Vec2::new(a.x, -142.0),
                    13.5,
                    storybook::INK,
                    Anchor::CENTER,
                );
                d.txt(
                    "点落点",
                    Vec2::new(b.x, -142.0),
                    13.5,
                    storybook::INK,
                    Anchor::CENTER,
                );
            }
        }
        _ => {}
    }
    if s.pos.in_check() {
        d.left("正在被将军", x, -45.0, 18.0, AMBER_INK);
    }
    if !s.message.is_empty() {
        d.para(&s.message, -76.0, 16.0, JADE);
    }
    if s.moves.contains(&Play::Pass) && !s.auto_turn() {
        button(d, "停一手", -155.0, Command::Pass, false);
    }
}

fn stone_counts(d: &mut Draw, label: &str, black: u32, white: u32) {
    d.round(
        Vec2::new(225.0, -40.0),
        Vec2::new(211.0, 33.0),
        Color::srgb(0.92, 0.90, 0.78),
        2.0,
    );
    d.left(label, 126.0, -40.0, 15.0, MUTED);
    for (x, shade, n) in [(187.0, 0, black), (260.0, 1, white)] {
        d.marble(Vec2::new(x, -40.0), 17.0, shade);
        d.left(&n.to_string(), x + 15.0, -40.0, 16.0, storybook::INK);
    }
}

fn go_score_text(count: &go::Count) -> String {
    let [black, white] = [Side::First, Side::Second].map(|s| count.before_komi(s));
    let lead = count.lead_quarters();
    let shared = if count.shared > 0 {
        format!("共管 {} 点，各计一半\n", count.shared)
    } else {
        String::new()
    };
    format!(
        "黑 {black} 子　白 {white} 子\n{shared}黑贴 3¾ 子\n{}胜 {} 子",
        if lead > 0 { "黑" } else { "白" },
        lead.unsigned_abs() as f32 / 4.0
    )
}

pub(in crate::game) fn render(
    mut commands: Commands,
    mut stage: ResMut<BoardStage>,
    art: Res<BoardArt>,
    story: Res<StoryArt>,
    font: Res<UiFont>,
    bindings: Res<InputBindings>,
    existing: Query<Entity, With<BoardVisual>>,
) {
    if !stage.dirty {
        return;
    }
    stage.dirty = false;
    for e in &existing {
        commands.entity(e).try_despawn();
    }
    let mut d = Draw {
        commands: &mut commands,
        font: &font,
        art: &art,
        story: &story,
    };
    d.round(
        Vec2::new(225.0, -2.0),
        Vec2::new(237.0, 394.0),
        storybook::EDGE,
        1.0,
    );
    d.round(
        Vec2::new(225.0, 0.0),
        Vec2::new(234.0, 389.0),
        storybook::CREAM,
        1.2,
    );
    let title = match &stage.pos.game {
        Game::Go(g) => format!("围棋 · {}", g.size.label()),
        _ => stage.kind.short_title().into(),
    };
    let title_width = 75.0 + title.chars().count() as f32 * 23.0;
    let badge = Vec2::new(-329.0 + title_width * 0.5, 232.0);
    d.round(
        badge - Vec2::Y * 2.0,
        Vec2::new(title_width, 44.0),
        storybook::EDGE,
        2.0,
    );
    d.round(
        badge,
        Vec2::new(title_width - 2.0, 42.0),
        storybook::CREAM,
        2.1,
    );
    if let Some(icon) = story.cover(stage.kind, 43.0) {
        d.sprite(icon, Vec2::new(-300.0, 232.0), 3.0);
    }
    d.left(&title, -271.0, 232.0, 23.0, storybook::INK);
    let mode = if stage.mode == BoardMode::Computer {
        format!("{} · {}", stage.mode.label(), stage.difficulty.label())
    } else {
        stage.mode.label().into()
    };
    d.round(
        Vec2::new(225.0, 231.0),
        Vec2::new(235.0, 37.0),
        storybook::PINE,
        2.0,
    );
    d.txt(
        &mode,
        Vec2::new(225.0, 232.0),
        18.0,
        storybook::CREAM,
        Anchor::CENTER,
    );
    board(&mut d, &stage.pos);
    let count = match &stage.pos.game {
        Game::Go(g) if g.reviewer().is_some() || g.finished() => Some(g.count()),
        _ => None,
    };
    pieces(&mut d, &stage, count.as_ref());
    sidebar(&mut d, &stage, count.as_ref());
    let keys = &bindings.0[PlayerSlot::One.index()];
    let primary = keys.binding(InputAction::Primary).keyboard.label();
    let secondary = keys.binding(InputAction::Secondary).keyboard.label();
    let back = keys.binding(InputAction::Back).keyboard.label();
    let hint = if stage.result.is_some() {
        format!("{primary} 再来一盘  ·  {back} 回大厅")
    } else if stage.go_reviewer().is_some() {
        let reset = keys.binding(InputAction::Reset).keyboard.label();
        format!("{primary} 标记死活  ·  {secondary} 确认  ·  {reset} 续弈")
    } else if let Some(l) = &stage.lesson
        && l.solved
    {
        let next = if l.number + 1 == lesson::COUNT {
            "和电脑下棋"
        } else {
            "下一课"
        };
        format!("{primary} {next}  ·  {back} 回大厅")
    } else if stage.auto_turn() {
        let pause = keys.binding(InputAction::Start).keyboard.label();
        format!("{pause} 暂停  ·  {back} 回大厅")
    } else {
        let alt = if stage.lesson.is_some() {
            "提示"
        } else if stage.moves.contains(&Play::Pass) {
            "停着"
        } else {
            "取消"
        };
        format!("方向移动  ·  {primary} 确认  ·  {secondary} {alt}")
    };
    d.round(
        Vec2::new(-119.0, -232.0),
        Vec2::new(412.0, 34.0),
        storybook::CREAM,
        2.0,
    );
    d.left(&hint, -314.0, -232.0, 15.0, storybook::INK);
    if stage.result.is_none() && stage.go_reviewer().is_none() {
        d.button(
            if stage.lesson.is_some() {
                "重试本课"
            } else {
                "重新开局"
            },
            Vec2::new(168.0, -232.0),
            Vec2::new(102.0, 34.0),
            Command::Reset,
            false,
        );
    }
    d.button(
        "回大厅",
        Vec2::new(285.0, -232.0),
        Vec2::new(103.0, 34.0),
        Command::Back,
        false,
    );
}

#[derive(Component)]
pub(in crate::game) struct GuideRing;

pub(in crate::game) fn pulse(time: Res<Time>, mut rings: Query<&mut Transform, With<GuideRing>>) {
    for mut ring in &mut rings {
        ring.scale = Vec3::splat(1.06 + 0.10 * (time.elapsed_secs() * 3.5).sin());
    }
}
