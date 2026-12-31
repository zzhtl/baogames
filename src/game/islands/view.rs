mod adventure;
mod effects;
mod journey;
mod roles;
use super::{Game, Stage, brawl, dive, glide, mine, paint, ruins, spirits};
use super::{dragon, escort, knight, mage, ninja};
use crate::common::render::{UiFont, pixel_font, set_text};
use crate::common::settings::{InputAction, InputBindings};
use crate::game::model::{GameEntity, GameKind, GameSession, SaveData};
use crate::game::storybook::collection::Light;
use crate::game::storybook::{CREAM, HONEY, INK, StoryArt, TileArt};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::text::FontHinting;

const NAVY: Color = Color::srgb(0.085, 0.15, 0.23);
const MINT: Color = Color::srgb(0.35, 0.96, 0.80);
const CORAL: Color = Color::srgb(1., 0.48, 0.48);
const PINK: Color = Color::srgb(1., 0.38, 0.66);
const ICE: Color = Color::srgb(0.19, 0.83, 1.);
const FIRE: Color = Color::srgb(1., 0.33, 0.06);

#[derive(Component)]
pub(in crate::game) struct Picture;
#[derive(Component)]
pub(in crate::game) struct Panel;
#[derive(Component)]
pub(in crate::game) struct Label;

pub(in crate::game) fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    kind: GameKind,
    level: u8,
    width: f32,
) {
    let size = Vec2::new(width, 540.);
    let bg = match kind {
        GameKind::Escort if level >= 6 => art.collection.voyage(3, size),
        GameKind::Knight if level >= 6 => art.collection.realm(3, size),
        GameKind::Spirits if level >= 6 => art.collection.island(3, size),
        GameKind::Dive if level >= 6 => art.collection.voyage(1, size),
        GameKind::Glide if level >= 6 => art.collection.voyage(3, size),
        GameKind::Mine if (level - 1) / 5 % 2 == 1 => art.collection.horizon(4, size),
        _ => art.scene(kind, size),
    };
    if kind != GameKind::Journey {
        commands.spawn((bg, Transform::from_xyz(0., 0., -10.), GameEntity));
    }
    // 九宫格裁切信息会留在实体上，面板和普通精灵要分别复用。
    for _ in 0..300 {
        commands.spawn((Sprite::default(), Visibility::Hidden, Picture, GameEntity));
    }
    for _ in 0..56 {
        commands.spawn((Sprite::default(), Visibility::Hidden, Panel, GameEntity));
    }
    // 仙市的十六张货签每张有名称和价格两行。
    let labels = if kind == GameKind::Journey { 44 } else { 32 };
    for _ in 0..labels {
        commands.spawn((
            Text2d::default(),
            pixel_font(font, 16.),
            FontHinting::Enabled,
            Visibility::Hidden,
            Label,
            GameEntity,
        ));
    }
    commands.insert_resource(Stage::new(kind, level));
}

struct Draw<'a> {
    art: &'a StoryArt,
    sprite: &'a mut dyn FnMut(Sprite, Vec2, f32, f32),
    text: &'a mut dyn FnMut(&str, Vec2, f32, Color),
    primary: &'a str,
    secondary: &'a str,
    t: f32,
}

impl Draw<'_> {
    fn stats(&mut self, label: &str) {
        let at = Vec2::new(34., 241.);
        self.panel(at, Vec2::new(302., 38.), NAVY, 14.);
        (self.text)(label, at, 17., CREAM);
    }

    fn guide(&mut self, message: &str, keys: &str) {
        self.panel(Vec2::Y * -237., Vec2::new(680., 46.), NAVY, 14.);
        self.line(
            Vec2::new(0., -250.),
            Vec2::new(0., -224.),
            3.,
            CREAM.with_alpha(0.6),
            15.,
        );
        (self.text)(message, Vec2::new(-169., -237.), 17., HONEY);
        (self.text)(keys, Vec2::new(171., -237.), 16., MINT);
    }

    fn panel(&mut self, at: Vec2, size: Vec2, color: Color, z: f32) {
        (self.sprite)(self.art.rounded(size, color), at, z, 0.);
    }

    fn disc(&mut self, at: Vec2, size: Vec2, color: Color, z: f32) {
        (self.sprite)(self.art.collection.form(6, size * 1.14, color), at, z, 0.);
    }

    fn shadow(&mut self, at: Vec2, width: f32) {
        self.disc(
            at,
            Vec2::new(width, width * 0.23),
            NAVY.with_alpha(0.34),
            -0.5,
        );
    }

    fn actor(&mut self, index: usize, at: Vec2, size: f32, flipped: bool, angle: f32) {
        let mut sprite = self.art.collection.islander(index, size);
        sprite.flip_x = flipped;
        (self.sprite)(sprite, at, 3., angle);
    }

    fn token(&mut self, index: usize, at: Vec2, size: f32) {
        (self.sprite)(self.art.collection.token(index, size), at, 18., 0.);
    }

    fn meter(&mut self, center: Vec2, width: f32, fraction: f32, color: Color) {
        self.panel(
            center,
            Vec2::new(width, 10.),
            Color::BLACK.with_alpha(0.5),
            16.,
        );
        if fraction > 0. {
            let pos = center - Vec2::X * width * (1. - fraction) * 0.5;
            self.panel(pos, Vec2::new(width * fraction, 10.), color, 17.);
        }
    }

    fn intro(&mut self, stage: &Stage, session: &GameSession) {
        let goals = stage.goals(session);
        self.panel(Vec2::new(34., 241.), Vec2::new(302., 38.), NAVY, 14.);
        for (i, (x, label)) in [-73., 17., 126.].into_iter().zip(goals.names).enumerate() {
            self.token(4, Vec2::new(x - if i == 0 { 30. } else { 45. }, 241.), 20.);
            (self.text)(label, Vec2::new(x, 241.), 15., CREAM);
        }
        let bob = 4. * (self.t * 2.8).sin();
        for (x, color) in [(-137., ICE), (137., HONEY)] {
            let at = Vec2::new(x, 80.);
            self.glow(at, 421., color, -3.);
            for i in 0..8 {
                let angle = i as f32 * 2.4 + self.t * 0.48 * x.signum();
                self.spark(
                    at + Vec2::from_angle(angle) * (88. + i as f32 * 6.),
                    18. + (angle * 7.).sin() * 12.,
                    CREAM,
                );
            }
        }
        let atlas = &self.art.collection;
        let (chapters, tips, action) = match &stage.game {
            Game::Journey(g) => return self.journey_intro(g),
            Game::Escort(_) => {
                (self.sprite)(atlas.role(1, 143.), Vec2::new(-210., 65. + bob), 1., 0.);
                (self.sprite)(atlas.role(0, 175.), Vec2::new(-46., 94. - bob), 3., 0.09);
                (self.sprite)(atlas.role(3, 182.), Vec2::new(181., 80. + bob), 2., 0.);
                (
                    &escort::CHAPTERS[..],
                    format!(
                        "方向移动   按住 {} 射击   {} 开盾反弹蜂刺",
                        self.primary, self.secondary
                    ),
                    "起航",
                )
            }
            Game::Ninja(_) => {
                (self.sprite)(atlas.role(4, 195.), Vec2::new(-113., 72. + bob), 3., 0.);
                (self.sprite)(atlas.role(5, 156.), Vec2::new(129., 49.), 2., 0.);
                (self.sprite)(atlas.role(6, 94.), Vec2::new(60., 157. - bob), 3., 0.2);
                (
                    &ninja::CHAPTERS[..],
                    format!(
                        "{} 等待   {} 隐身一步   红格危险   黄线预告下轮",
                        self.primary, self.secondary
                    ),
                    "潜入",
                )
            }
            Game::Knight(_) => {
                (self.sprite)(atlas.hero(1, 237.), Vec2::new(-119., 69. + bob), 3., 0.);
                let mut foe = atlas.hero(if session.level >= 6 { 7 } else { 3 }, 196.);
                foe.flip_x = true;
                (self.sprite)(foe, Vec2::new(136., 67. - bob), 2., 0.);
                (
                    &knight::CHAPTERS[..],
                    format!(
                        "左右移动   {} 挥剑   {} 挡蓝光   红光往左退",
                        self.primary, self.secondary
                    ),
                    "闯关",
                )
            }
            Game::Mage(_) => {
                (self.sprite)(atlas.hero(4, 202.), Vec2::new(-146., 84. + bob), 3., 0.);
                (self.sprite)(atlas.hero(12, 100.), Vec2::new(17., 99. - bob), 3., 0.);
                (self.sprite)(atlas.hero(6, 173.), Vec2::new(185., 75. + bob), 3., 0.);
                (
                    &mage::CHAPTERS[..],
                    format!(
                        "上下换路   {} 火球   左右布雷阵 35   {} 冰封 60",
                        self.primary, self.secondary
                    ),
                    "守城",
                )
            }
            Game::Dragon(_) => {
                (self.sprite)(atlas.hero(8, 215.), Vec2::new(-96., 79.), 3., 0.);
                let mut drake = atlas.hero(10, 200.);
                drake.flip_x = true;
                (self.sprite)(drake, Vec2::new(105., 101. + bob), 3., 0.);
                self.token(0, Vec2::new(8., 33. - bob), 44.);
                (
                    &dragon::CHAPTERS[..],
                    format!(
                        "采果后 {} 喂龙   {} 喷火破笼   护送龙蛋回蓝龙身边",
                        self.primary, self.secondary
                    ),
                    "启程",
                )
            }
            Game::Mine(_) => {
                (self.sprite)(atlas.mine(1, 216.), Vec2::new(-68., 82. + bob), 3., 0.);
                (self.sprite)(atlas.mine(3, 142.), Vec2::new(105., 49.), 2., 0.);
                (self.sprite)(atlas.mine(2, 71.), Vec2::new(107., 158. - bob), 3., 0.);
                (
                    &mine::CHAPTERS[..],
                    format!(
                        "{} 跳跃   {} 钻墙   跳起再钻拿金晶   三连得护罩",
                        self.primary, self.secondary
                    ),
                    "开车",
                )
            }
            Game::Dive(_) => {
                (self.sprite)(
                    atlas.explorer_art(4, 210.),
                    Vec2::new(-121., 75. + bob),
                    3.,
                    -0.1,
                );
                (self.sprite)(atlas.explorer_art(5, 139.), Vec2::new(98., 23.), 2., 0.);
                (self.sprite)(
                    atlas.explorer_art(6, 97.),
                    Vec2::new(166., 155. - bob),
                    3.,
                    0.1,
                );
                (
                    &dive::CHAPTERS[..],
                    format!(
                        "{} 加速   {} 声波解锁、催眠水母   收齐宝箱返航",
                        self.primary, self.secondary
                    ),
                    "下潜",
                )
            }
            Game::Glide(_) => {
                (self.sprite)(
                    atlas.explorer_art(9, 244.),
                    Vec2::new(-95., 79. + bob),
                    3.,
                    0.,
                );
                (self.sprite)(atlas.racer(7, 142.), Vec2::new(140., 103. - bob), 2., 0.);
                (
                    &glide::CHAPTERS[..],
                    format!(
                        "按住 {} 爬升   松开下降   {} 冲过电环   绿区降落",
                        self.primary, self.secondary
                    ),
                    "起飞",
                )
            }
            Game::Brawl(_) => {
                for (i, x, color) in [(1, -151., MINT), (2, 151., CORAL)] {
                    self.platform(Vec2::new(x, -24.), color);
                    let mut sprite = atlas.explorer_art(i, 202.);
                    sprite.flip_x = x > 0.;
                    (self.sprite)(sprite, Vec2::new(x, 80. + bob * x.signum()), 3., 0.);
                }
                self.disc(Vec2::Y * 69., Vec2::splat(62.), NAVY, 4.);
                (self.text)("VS", Vec2::Y * 69., 25., HONEY);
                (
                    &brawl::CHAPTERS[..],
                    format!(
                        "左右移动   {} 出拳   {} 二段跳   蓝圈时起跳反击",
                        self.primary, self.secondary
                    ),
                    "对战",
                )
            }
            Game::Ruins(_) => {
                self.shadow(Vec2::new(-123., -23.), 175.);
                self.actor(8, Vec2::new(-128., 78. + bob), 207., false, 0.);
                self.actor(9, Vec2::new(155., 53. - bob), 130., true, 0.);
                self.actor(10, Vec2::new(43., 140. + bob), 99., false, -0.17);
                (
                    &ruins::CHAPTERS[..],
                    format!(
                        "{} 挥剑敲铃   {} 冲破紫盾   躲开追踪红圈再进门",
                        self.primary, self.secondary
                    ),
                    "出发",
                )
            }
            Game::Spirits(duel) => {
                for (i, x) in [(duel.ally, -157.), (duel.foe, 157.)] {
                    self.platform(Vec2::new(x, -27.), if x > 0. { CORAL } else { MINT });
                    self.actor(i, Vec2::new(x, 77. + bob * x.signum()), 210., x > 0., 0.);
                }
                self.disc(Vec2::Y * 68., Vec2::splat(68.), NAVY, 3.2);
                (self.text)("VS", Vec2::Y * 68., 28., HONEY);
                (
                    &spirits::CHAPTERS[..],
                    format!(
                        "左右选招   {} 确认   {} 换伙伴   三色合击打断反击",
                        self.primary, self.secondary
                    ),
                    "迎战",
                )
            }
            Game::Paint(_) => {
                for (x, color, i) in [(-140., MINT, 12), (140., PINK, 13)] {
                    self.disc(Vec2::new(x, 12.), Vec2::new(245., 104.), color, 0.);
                    self.actor(i, Vec2::new(x, 89. + x.signum() * bob), 191., x > 0., 0.);
                }
                self.actor(15, Vec2::new(0., 20.), 107., false, 0.);
                (
                    &paint::CHAPTERS[..],
                    format!(
                        "按住 {} 喷墨   满能量 {} 泼墨   抢光圈扩大地盘",
                        self.primary, self.secondary
                    ),
                    "开赛",
                )
            }
        };
        let (title, story) = chapters[session.level as usize - 1];
        self.panel(
            Vec2::new(0., -147.),
            Vec2::new(663., 192.),
            NAVY.with_alpha(0.95),
            10.,
        );
        (self.text)(title, Vec2::Y * -78., 28., HONEY);
        (self.text)(story, Vec2::Y * -117., 20., Color::WHITE);
        (self.text)(&tips, Vec2::Y * -157., 17., MINT);
        self.panel(Vec2::Y * -206., Vec2::new(260., 44.), HONEY, 11.);
        (self.text)(
            &format!("点击或按 {} {}", self.primary, action),
            Vec2::Y * -206.,
            20.,
            NAVY,
        );
    }
}

type TextParts<'a> = (
    &'a mut Text2d,
    &'a mut Transform,
    &'a mut TextFont,
    &'a mut TextColor,
    &'a mut Visibility,
);
type SpriteParts<'a> = (&'a mut Sprite, &'a mut Transform, &'a mut Visibility);
type LabelsOnly = (With<Label>, Without<Picture>, Without<Panel>);

pub(in crate::game) fn render(
    (stage, session, save): (Res<Stage>, Res<GameSession>, Res<SaveData>),
    art: Res<StoryArt>,
    bindings: Res<InputBindings>,
    (mut images, mut floor): (ResMut<Assets<Image>>, Local<Option<Handle<Image>>>),
    mut pictures: Query<SpriteParts, With<Picture>>,
    mut panels: Query<SpriteParts, (With<Panel>, Without<Picture>)>,
    mut labels: Query<TextParts, LabelsOnly>,
) {
    if !stage.is_changed() {
        return;
    }
    let mut sprites = pictures.iter_mut();
    let mut slices = panels.iter_mut();
    let mut texts = labels.iter_mut();
    let mut draw = Draw {
        art: &art,
        primary: bindings.0[0].binding(InputAction::Primary).keyboard.label(),
        secondary: bindings.0[0]
            .binding(InputAction::Secondary)
            .keyboard
            .label(),
        t: stage.frame as f32 / 60.,
        sprite: &mut |image, at, z, angle| {
            let target = if image.image_mode.uses_slices() {
                slices.next()
            } else {
                sprites.next()
            };
            let (mut sprite, mut transform, mut visible) = target.expect("群岛精灵池不足");
            *sprite = image;
            *transform = Transform::from_translation(at.extend(z))
                .with_rotation(Quat::from_rotation_z(angle));
            *visible = Visibility::Inherited;
        },
        text: &mut |value, at, size, ink| {
            let (mut text, mut transform, mut font, mut color, mut visible) =
                texts.next().expect("群岛文字池不足");
            set_text(&mut text, value);
            if font.font_size != size {
                font.font_size = size;
            }
            if color.0 != ink {
                color.0 = ink;
            }
            transform.translation = at.extend(30.);
            *visible = Visibility::Inherited;
        },
    };
    if let Game::Journey(g) = &stage.game {
        let offset = (0.5 - g.pos.x / g.finish()) * 198.;
        (draw.sprite)(
            art.journey.vista(session.level, Vec2::new(1172., 540.)),
            Vec2::X * offset,
            -10.,
            0.,
        );
    }
    let pos = Vec2::new(-234., 241.);
    draw.panel(pos, Vec2::new(212., 38.), NAVY, 14.);
    let mask = if stage.ready {
        save.level_stars(&session)
    } else {
        stage.goals(&session).mask
    };
    if let Some((name, until)) = stage.gift
        && stage.frame < until
    {
        (draw.text)(&format!("奇遇 · {name}"), pos - Vec2::X * 32., 16., HONEY);
    } else {
        (draw.text)(
            &format!("{}  {:02} 关", session.kind.short_title(), session.level),
            pos - Vec2::X * 32.,
            16.,
            CREAM,
        );
    }
    for i in 0..3 {
        let at = Vec2::new(-181. + i as f32 * 19., 241.);
        (draw.sprite)(art.challenge_star(mask, i, 20.), at, 18., 0.);
    }
    if stage.ready {
        draw.intro(&stage, &session);
    } else {
        match &stage.game {
            Game::Escort(game) => draw.escort(game, &session),
            Game::Ninja(game) => draw.ninja(game, &session),
            Game::Knight(game) => draw.knight(game, &session),
            Game::Journey(game) => draw.journey(game, &session),
            Game::Mage(game) => draw.mage(game, &session),
            Game::Dragon(game) => draw.dragon(game, &session),
            Game::Mine(game) => draw.mine(game, &session),
            Game::Brawl(game) => draw.brawl(game, stage.frame),
            Game::Glide(game) => draw.glide(game, &session),
            Game::Dive(game) => draw.dive(game),
            Game::Ruins(game) => draw.ruins(game, &session, stage.frame),
            Game::Spirits(duel) => draw.duel(duel),
            Game::Paint(game) => {
                let deck = paint_floor(game, &mut images, &mut floor);
                draw.paint(game, stage.frame, &deck);
            }
        }
    }
    for (_, _, mut visible) in sprites.chain(slices) {
        *visible = Visibility::Hidden;
    }
    for (_, _, _, _, mut visible) in texts {
        *visible = Visibility::Hidden;
    }
}

impl Draw<'_> {
    fn ruins(&mut self, game: &ruins::Ruins, session: &GameSession, frame: u32) {
        let bob = (self.t * 4.).sin();
        let gold = Color::srgb(1., 0.85, 0.33);
        self.motes(MINT);
        if let Some((p, t)) = game.curse {
            self.disc(p, Vec2::splat(110.), FIRE.with_alpha(0.37), 0.);
            self.ring(p, 55., FIRE, 0.1);
            if t <= 12 {
                self.burst(p, 71., 1. - t as f32 / 12., FIRE);
            } else {
                self.ring(p, (t - 12) as f32, CORAL, 0.2);
                self.spark(p, 39., FIRE);
            }
        }
        if game.echo > 0 {
            let center = game.bells[game.rung - 1];
            let t = 1. - game.echo as f32 / 32.;
            for offset in [0., 0.23, 0.46] {
                if t > offset {
                    self.ring(center, (t - offset) * 149., HONEY.with_alpha(1. - t), 0.);
                }
            }
            for i in 0..8 {
                let dir = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4 + t * 0.56);
                self.spark(center + dir * (40. + t * 59.), 33. * (1. - t), HONEY);
            }
        }
        for &p in &game.pillars {
            self.shadow(p - Vec2::Y * 20., 54.);
            self.actor(11, p + Vec2::Y * 8., 67., false, 0.);
        }
        for (i, &p) in game.vents.iter().enumerate() {
            let phase = ruins::Ruins::fire_phase(frame, i);
            let (size, color) = match phase {
                108.. => (55. + bob * 4., CORAL),
                70.. => (30., HONEY),
                _ => (16., NAVY.with_alpha(0.4)),
            };
            if (70..108).contains(&phase) {
                self.ring(p, 29. + (108 - phase) as f32 * 0.45, FIRE, 0.2);
            }
            self.disc(p, Vec2::splat(57.), color, 0.);
            (self.sprite)(self.art.collection.token(17, size), p, 0.2, 0.);
        }
        let gate = if game.open() {
            TileArt::OpenGate
        } else {
            TileArt::ClosedGate
        };
        if game.open() {
            self.disc(
                game.gate,
                Vec2::splat(86. + 5. * bob),
                gold.with_alpha(0.8),
                0.,
            );
        }
        (self.sprite)(self.art.tile(gate, 77.), game.gate + Vec2::Y * 5., 1., 0.);
        for (i, &p) in game.bells.iter().enumerate() {
            let next = i == game.rung;
            let color = if i < game.rung {
                MINT
            } else if next {
                gold
            } else {
                CREAM
            };
            if next {
                self.disc(p, Vec2::splat(68. + bob * 5.), gold.with_alpha(0.52), 0.);
            }
            self.shadow(p - Vec2::Y * 20., 46.);
            if i < game.rung {
                (self.sprite)(self.art.collection.token(4, 30.), p, 1., 0.);
            } else {
                (self.sprite)(
                    self.art
                        .collection
                        .islander(10, if next { 60. } else { 48. }),
                    p + Vec2::Y * (4. + bob * 3.),
                    1.,
                    if next { bob * 0.13 } else { 0. },
                );
            }
            let num = p + Vec2::new(-23., 21.);
            self.disc(num, Vec2::splat(27.), NAVY, 14.);
            (self.text)(&(i + 1).to_string(), num, 18., color);
        }
        for ghost in &game.ghosts {
            let size = if ghost.boss { 88. } else { 49. };
            let pos = ghost.pos + Vec2::Y * (6. + bob * 4.);
            self.shadow(ghost.pos - Vec2::Y * 14., size * 0.85);
            let mut sprite = self.art.collection.islander(9, size);
            sprite.flip_x = ghost.pos.x > game.pos.x;
            if ghost.stun > 0 {
                sprite.color = CORAL;
            }
            (self.sprite)(sprite, pos, 2., bob * 0.08);
            if ghost.ward {
                let purple = Color::srgb(0.69, 0.18, 1.);
                self.glow(pos, 129., purple, 1.);
                self.ring(pos, 34. + bob * 3., purple, 3.);
                for i in 0..3 {
                    let dir = Vec2::from_angle(self.t * 3. + i as f32 * 2.094);
                    self.spark(pos + dir * 35., 23., CREAM);
                }
            }
            if ghost.boss {
                self.meter(pos + Vec2::Y * 43., 72., ghost.hp as f32 / 5., CORAL);
            }
        }
        let p = game.pos;
        let flip = game.facing.x < 0.;
        if game.swing >= 14 {
            let f = (22 - game.swing) as f32 / 8.;
            self.slash(
                p,
                58. + 9. * f,
                game.facing.to_angle() + 2.2 - f * 4.8,
                HONEY,
            );
        }
        if game.dash > 50 {
            self.jet(p, game.facing, 134., ICE);
            for i in 1..4 {
                self.disc(
                    p - game.facing * i as f32 * 12.,
                    Vec2::splat(45. - i as f32 * 6.),
                    MINT.with_alpha(0.52),
                    2.2,
                );
            }
        }
        if game.dash > 0 {
            self.meter(p - Vec2::Y * 34., 44., 1. - game.dash as f32 / 60., MINT);
        }
        self.shadow(p - Vec2::Y * 19., 53.);
        let mut hero = self.art.collection.islander(8, 60.);
        if game.hurt > 0 && game.hurt % 10 < 5 {
            hero.color = CORAL.with_alpha(0.55);
        }
        hero.flip_x = flip;
        (self.sprite)(
            hero,
            p + Vec2::Y * (5. + game.stride.sin().abs() * 4.),
            5.,
            game.stride.sin() * 0.08
                + (game.swing as f32 - 14.).max(0.) * if flip { 0.05 } else { -0.05 },
        );

        self.panel(Vec2::new(34., 241.), Vec2::new(302., 38.), NAVY, 14.);
        for i in 0..3 {
            let pos = Vec2::new(-95. + i as f32 * 27., 242.);
            if i < session.lives {
                self.token(0, pos, 26.);
            } else {
                self.disc(pos, Vec2::splat(17.), INK, 15.);
            }
        }
        (self.text)(
            &format!("风铃  {} / {}", game.rung, game.bells.len()),
            Vec2::new(28., 241.),
            17.,
            HONEY,
        );
        (self.text)(
            &format!("{} 分", session.score),
            Vec2::new(133., 241.),
            16.,
            CREAM,
        );
        let hint =
            if game.chain_time > 0
                && game.curse.is_none()
                && !game
                    .ghosts
                    .iter()
                    .any(|g| g.ward && g.pos.distance(game.pos) < 95.)
            {
                format!(
                    "{} 秒内敲 {} 号铃，连响加分",
                    game.chain_time.min(300).div_ceil(60),
                    game.rung + 1
                )
            } else if game.open() {
                "风铃齐鸣，走进金色拱门".into()
            } else if game.ghosts.iter().any(|g| {
                g.ward && (g.pos.distance(game.pos) < 123. || game.rung == game.bells.len())
            }) {
                "冲向紫盾，击破守卫！".into()
            } else if let Some(p) = game.bells.get(game.rung) {
                if game.pos.distance(*p) <= 61. {
                    "挥剑敲响身边的风铃！".into()
                } else {
                    format!("靠近 {} 号风铃，挥剑敲响它", game.rung + 1)
                }
            } else {
                "击败雾王，打开拱门".into()
            };
        self.panel(Vec2::Y * -236., Vec2::new(678., 48.), NAVY, 14.);
        (self.text)(&hint, Vec2::new(-188., -236.), 18., HONEY);
        (self.text)(
            &format!("按住 {} 挥剑", self.primary),
            Vec2::new(55., -236.),
            17.,
            CREAM,
        );
        (self.text)(
            &format!("{} 冲刺", self.secondary),
            Vec2::new(179., -236.),
            17.,
            MINT,
        );
        self.meter(
            Vec2::new(272., -236.),
            89.,
            1. - game.dash as f32 / 60.,
            MINT,
        );
    }
}

impl Draw<'_> {
    fn platform(&mut self, at: Vec2, color: Color) {
        self.disc(
            at - Vec2::Y * 4.,
            Vec2::new(268., 51.),
            NAVY.with_alpha(0.65),
            -2.,
        );
        self.disc(at, Vec2::new(265., 49.), color, -1.9);
        self.disc(at, Vec2::new(248., 41.), NAVY.with_alpha(0.66), -1.8);
        self.shadow(at, 191.);
    }

    fn duel(&mut self, d: &spirits::Duel) {
        use spirits::{ACTION_SIZE, ELEMENTS, NAMES, TEAM_HP, action_pos};
        let dark = NAVY.with_alpha(0.92);
        let turn = Vec2::new(34., 241.);
        let colors = [MINT, FIRE, ICE];
        let combo = d.linked() && d.choice == 2;
        self.motes(colors[d.ally]);
        if combo && d.animation > 0 {
            let t = (48 - d.animation) as f32 / 48.;
            let strength = (t * std::f32::consts::PI).sin();
            for (i, tint) in colors.into_iter().enumerate() {
                let angle = t * 3.8 + i as f32 * 2.094;
                let at = Vec2::from_angle(angle) * Vec2::new(94., 71.);
                self.glow(at, 221., tint.with_alpha(strength * 0.88), 0.);
                if t < 0.38 && i != d.ally {
                    let side = if i == (d.ally + 1) % 3 { 1. } else { -1. };
                    let companion = Vec2::new(-274. + 65. * t, 12. + side * 56.);
                    self.actor(i, companion, 80., false, -side * 0.08);
                }
            }
            self.ring(Vec2::ZERO, 119. * strength, HONEY.with_alpha(strength), 1.);
        }
        self.panel(turn, Vec2::new(302., 38.), NAVY, 14.);
        (self.text)(
            &format!("回合 {}    ·    星印", d.turn + 1),
            turn - Vec2::X * 54.,
            17.,
            CREAM,
        );
        for i in 0..3 {
            let at = turn + Vec2::X * (54. + 33. * i as f32);
            if d.seals & (1 << i) != 0 {
                self.disc(at, Vec2::splat(26.), colors[i], 16.);
                (self.text)(ELEMENTS[i], at, 15., NAVY);
            } else {
                self.disc(at, Vec2::splat(19.), Color::srgb(0.25, 0.32, 0.4), 16.);
            }
        }
        for (x, i, element, hp, max, color) in [
            (-181., d.ally, d.ally, d.hp, TEAM_HP, MINT),
            (181., d.foe, d.element(), d.foe_hp, d.max_hp, CORAL),
        ] {
            let enemy = x > 0.;
            self.panel(Vec2::new(x, 164.), Vec2::new(317., 88.), dark, 14.);
            let badge = Vec2::new(x - 127., 183.);
            self.disc(
                badge,
                Vec2::splat(27.),
                [MINT, CORAL, Color::srgb(0.42, 0.8, 1.)][element],
                16.,
            );
            (self.text)(ELEMENTS[element], badge, 17., NAVY);
            (self.text)(NAMES[i], Vec2::new(x - 60., 183.), 20., CREAM);
            (self.text)(
                &format!("{hp} / {max}"),
                Vec2::new(x + 96., 183.),
                17.,
                Color::WHITE,
            );
            self.meter(Vec2::new(x, 162.), 276., hp as f32 / max as f32, color);
            let hint = if enemy && d.animation > 0 && (combo || d.heavy() && d.choice == 1) {
                "反击已被打断".into()
            } else if enemy {
                format!(
                    "下招   {}   ·   {} 点伤害",
                    if d.heavy() { "重击" } else { "突袭" },
                    d.incoming()
                )
            } else if d.heavy() {
                if d.linked() {
                    "三色合击可打断重击".into()
                } else {
                    "格挡重击可反弹 5 点伤害".into()
                }
            } else if d.advantage() {
                "属性克制！攻击增强".into()
            } else {
                format!("换上{}能克制对手", NAMES[(d.element() + 1) % 3])
            };
            (self.text)(
                &hint,
                Vec2::new(x, 139.),
                15.,
                if enemy && d.heavy() { CORAL } else { CREAM },
            );

            let time = d.animation as f32;
            let impact = if enemy { 30. } else { 10. };
            let countered = d.choice == 1 && d.heavy() || combo || d.foe_hp == 0;
            let shake = if !enemy && countered {
                0.
            } else {
                (1. - (time - impact).abs() / 7.).max(0.)
            };
            let lunge = (1. - (time - if enemy { 14. } else { 34. }).abs() / 11.).max(0.);
            let guard = d.animation > 0 && d.choice == 1;
            let dx = if guard && !enemy || countered && enemy {
                0.
            } else {
                -x.signum() * lunge * 64.
            };
            let at = Vec2::new(
                x + dx + (time * 2.).sin() * shake * 7.,
                9. + (self.t * 3. + x).sin() * 4.,
            );
            self.platform(Vec2::new(x, -83.), color);
            self.glow(at, 281., colors[element].with_alpha(0.73), 0.);
            let strike = if enemy { 30 } else { 10 };
            let casting = if enemy {
                !guard || d.heavy()
            } else {
                !countered
            };
            if casting && d.animation > strike && d.animation <= strike + 17 {
                let progress = (strike + 17 - d.animation) as f32 / 17.;
                let origin = Vec2::new(-x * 0.65, 6.);
                let count = if combo { 3 } else { 1 };
                for i in 0..count {
                    let caster = if combo {
                        i
                    } else if enemy {
                        d.ally
                    } else {
                        d.element()
                    };
                    let height = if combo { (i as f32 - 1.) * 78. } else { 32. };
                    let p = origin.lerp(at, progress)
                        + Vec2::Y * height * (progress * std::f32::consts::PI).sin();
                    let tint = colors[caster];
                    self.line(origin, p, 53., tint, 4.);
                    self.glow(p, 117., tint, 4.2);
                    self.token([2, 17, 18][caster], p, 56.);
                }
            }
            if shake > 0. && casting {
                self.burst(
                    at - Vec2::X * x.signum() * 46.,
                    if combo { 148. } else { 94. },
                    (impact + 7. - time) / 14.,
                    if combo {
                        HONEY
                    } else {
                        colors[if enemy { d.ally } else { d.element() }]
                    },
                );
            }
            if guard && !enemy {
                self.ring(at, 97., MINT, 3.1);
                self.slash(at, 94., 0., ICE);
            }
            if enemy && d.choice == 0 && d.advantage() && (14..=30).contains(&d.animation) {
                self.panel(Vec2::new(0., 88.), Vec2::new(90., 28.), NAVY, 14.);
                (self.text)("属性克制", Vec2::new(0., 88.), 16., HONEY);
            }
            let size = if i == 7 { 212. } else { 190. };
            let zoom = if combo && !enemy {
                1. + lunge * 0.12
            } else {
                1.
            };
            self.actor(i, at, size * zoom, enemy, dx * 0.002);
            if shake > 0. && casting {
                let token = if guard && !enemy {
                    21
                } else {
                    [2, 17, 18][if enemy { d.ally } else { d.element() }]
                };
                self.token(token, at - Vec2::X * x.signum() * 60., 94. * shake);
                for sign in [-1., 1.] {
                    self.token(
                        4,
                        at + Vec2::new(-x.signum() * 96., 56. * sign),
                        47. * shake,
                    );
                }
            }
        }

        self.panel(Vec2::Y * -130., Vec2::new(674., 44.), dark, 14.);
        (self.text)(&d.message, Vec2::Y * -130., 18., CREAM);
        let next = (d.ally + 1) % 3;
        let moves = [
            (
                ["藤叶斩", "火花爪", "水波弹"][d.ally],
                format!("伤害  {}", d.strike()),
            ),
            (
                "格挡",
                if d.heavy() {
                    "反弹重击"
                } else {
                    "伤害减半"
                }
                .into(),
            ),
            (
                if d.linked() {
                    "三色合击"
                } else {
                    "星力爆发"
                },
                if d.charge == 3 {
                    format!("伤害  {}", d.special())
                } else {
                    format!("星力  {} / 3", d.charge)
                },
            ),
            ("换伙伴", NAMES[next].into()),
        ];
        for (i, (name, hint)) in moves.into_iter().enumerate() {
            let at = action_pos(i);
            let fill = if d.choice == i {
                HONEY
            } else if i == 2 && d.charge < 3 {
                Color::srgb(0.75, 0.79, 0.79)
            } else {
                CREAM
            };
            self.panel(at - Vec2::Y * 2., ACTION_SIZE + 4., NAVY, 14.);
            self.panel(at, ACTION_SIZE, fill, 15.);
            if i == 3 {
                (self.sprite)(
                    self.art.collection.islander(next, 43.),
                    at - Vec2::X * 52.,
                    16.,
                    0.,
                );
            } else {
                self.token([[2, 17, 18][d.ally], 21, 4][i], at - Vec2::X * 53., 34.);
            }
            (self.text)(name, at + Vec2::new(20., 10.), 19., NAVY);
            (self.text)(&hint, at + Vec2::new(20., -13.), 14., INK);
        }
        self.panel(Vec2::Y * -247., Vec2::new(506., 30.), dark, 14.);
        (self.text)(
            &format!(
                "左右选招     {} 确认     {} 换伙伴     也可直接点招式",
                self.primary, self.secondary
            ),
            Vec2::Y * -247.,
            15.,
            CREAM,
        );
    }
}

impl Draw<'_> {
    fn paint(&mut self, game: &paint::Paint, frame: u32, floor: &Handle<Image>) {
        use paint::{DURATION, FULL};
        let size = Vec2::new(600., 340.);
        for side in [-1., 1.] {
            self.panel(Vec2::new(301. * side, 0.), Vec2::new(3., 343.), CREAM, -5.);
            self.panel(Vec2::new(0., 171. * side), Vec2::new(603., 3.), CREAM, -5.);
        }
        (self.sprite)(StoryArt::picture(floor, size), Vec2::ZERO, -3., 0.);
        let p = game.beacon;
        let owner = match game.owner() {
            Some(0) => MINT,
            Some(_) => PINK,
            None => HONEY,
        };
        let remaining = paint::PERIOD - frame % paint::PERIOD;
        self.glow(p, 162., owner, -1.);
        self.ring(p, 42., NAVY, 0.);
        self.ring(p, 39., owner, 0.1);
        if remaining <= 120 {
            self.ring(p, 40. + remaining as f32 * 0.39, CREAM.with_alpha(0.9), 0.2);
        }
        for i in 0..6 {
            let dir = Vec2::from_angle(self.t * 1.9 + i as f32 * std::f32::consts::FRAC_PI_3);
            self.spark(p + dir * 42., 19., CREAM);
        }
        let timer = p + Vec2::Y * 48.;
        self.panel(timer, Vec2::new(86., 25.), NAVY, 12.);
        (self.text)(
            &format!("抢圈 {} 秒", remaining.div_ceil(60)),
            timer,
            15.,
            owner,
        );
        if let Some((pos, team, t)) = game.flare {
            self.burst(
                pos,
                117.,
                1. - t as f32 / 30.,
                if team == 0 { MINT } else { PINK },
            );
        }
        for &at in &game.crates {
            self.shadow(at - Vec2::Y * 17., 52.);
            self.actor(14, at, 56., false, 0.);
        }
        for (i, robot) in game.robots.iter().enumerate() {
            let color = if i == 0 { MINT } else { PINK };
            let pos = robot.pos;
            if robot.wave > 0 {
                let radius = paint::RADIUS[i] as f32;
                let f = robot.wave as f32 / 24.;
                for j in 0..14 {
                    let dir = Vec2::from_angle(j as f32 * 2.4);
                    let drop =
                        robot.center + dir * radius * (1. - f * f) * (0.82 + (j % 4) as f32 * 0.1);
                    self.disc(drop, Vec2::splat(16. * f), color, 1.);
                }
                self.burst(robot.center, radius, 1. - f, color);
                self.ring(
                    robot.center,
                    radius * (1. - f),
                    Color::WHITE.with_alpha(f),
                    4.,
                );
            }
            if robot.spray > 0 {
                self.line(pos, pos + robot.dir * 109., 29., color, 0.);
                for j in 0..7 {
                    let t = (self.t * 3.8 + j as f32 * 0.14).fract();
                    let drop = pos
                        + robot.dir * (25. + 68. * t)
                        + robot.dir.perp() * (j as f32 * 2.4).sin() * t * 30.;
                    self.disc(drop, Vec2::splat(11. - 6. * t), CREAM, 1.);
                }
            }
            self.shadow(pos - Vec2::Y * 17., 55.);
            self.disc(pos, Vec2::splat(55.), Color::WHITE.with_alpha(0.88), 0.2);
            self.actor(
                12 + i,
                pos + Vec2::Y * (4. + (self.t * 10.).sin() * 2.),
                60.,
                robot.dir.x < 0.,
                -0.09 * robot.dir.x,
            );
            for j in 0..3 {
                let at = pos + robot.dir * (36. + 10. * j as f32);
                self.disc(at, Vec2::splat(10. - j as f32 * 2.), color, 4.);
            }
            if i == 0 && pos.distance(game.beacon) > 72. {
                let tag = pos + Vec2::Y * 40.;
                self.panel(tag, Vec2::new(42., 23.), NAVY, 12.);
                (self.text)("我", tag, 15., MINT);
            }
        }

        let time = (DURATION - frame).div_ceil(60);
        self.panel(Vec2::new(34., 241.), Vec2::new(302., 38.), NAVY, 14.);
        (self.text)(
            &if time <= 5 {
                let lead = game.percent(0) - game.percent(1);
                format!("{time} 秒   ·   青队 {lead:+.1}%")
            } else {
                format!("剩余  {time:02} 秒")
            },
            Vec2::new(34., 241.),
            21.,
            if time <= 5 { CORAL } else { CREAM },
        );
        self.panel(Vec2::Y * 198., Vec2::new(590., 34.), NAVY, 14.);
        for (side, i, team, color) in [(-1., 0, "青", MINT), (1., 1, "粉", PINK)] {
            let percent = game.percent(i);
            (self.text)(
                &format!("{team}  {percent:.1}%"),
                Vec2::new(side * 236., 198.),
                17.,
                color,
            );
            let width = 3.45 * percent;
            self.panel(
                Vec2::new(side * (172.5 - width * 0.5), 198.),
                Vec2::new(width, 12.),
                color,
                15.,
            );
        }
        let charge = game.robots[0].charge;
        self.panel(Vec2::Y * -229., Vec2::new(680., 58.), NAVY, 14.);
        (self.text)(
            &format!("按住 {} 喷墨", self.primary),
            Vec2::new(-253., -229.),
            18.,
            CREAM,
        );
        self.meter(
            Vec2::new(-55., -229.),
            193.,
            charge as f32 / FULL as f32,
            MINT,
        );
        (self.text)(
            &format!("{:02}%", 100 * charge / FULL),
            Vec2::new(83., -229.),
            17.,
            MINT,
        );
        (self.text)(
            &format!("{} / 右键  泼墨", self.secondary),
            Vec2::new(218., -229.),
            18.,
            if charge == FULL { HONEY } else { CREAM },
        );
    }
}

fn paint_floor(
    game: &paint::Paint,
    images: &mut Assets<Image>,
    handle: &mut Option<Handle<Image>>,
) -> Handle<Image> {
    let floor = handle.get_or_insert_with(|| {
        let mut image = Image::new_fill(
            Extent3d {
                width: paint::W as u32,
                height: paint::H as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0; 4],
            TextureFormat::Rgba8UnormSrgb,
            default(),
        );
        image.sampler = ImageSampler::linear();
        images.add(image)
    });
    let image = images.get_mut(&*floor).expect("甲板纹理随对局保留");
    let data = image.data.as_mut().expect("甲板保留 CPU 像素");
    for (rgba, &ink) in data.as_chunks_mut::<4>().0.iter_mut().zip(&game.pixels) {
        *rgba = match ink {
            0 => [0, 200, 190, 225],
            1 => [253, 58, 128, 225],
            _ => [0; 4],
        };
    }
    floor.clone()
}
