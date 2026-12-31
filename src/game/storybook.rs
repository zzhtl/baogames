//! 绘本游戏共用的插画、图集和纸牌。素材随二进制内嵌，坐标仍使用各游戏自己的网格。
mod blocks;
pub mod collection;
mod journey;
use super::hud::hud_text_anchored;
use super::model::{GameEntity, GameKind};
use crate::common::render::UiFont;
use crate::common::settings::{InputAction, PlayerBindings};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use collection::CollectionArt;
use image::{DynamicImage, Rgba, RgbaImage};

const MEADOW: &[u8] = include_bytes!("../../assets/storybook/meadow.jpg");
pub const GUIDE: &[u8] = include_bytes!("../../assets/storybook/panda.png");
const COVERS: &[u8] = include_bytes!("../../assets/storybook/covers.png");
pub const TILES: &[u8] = include_bytes!("../../assets/storybook/tiles.png");
const CHESS: &[u8] = include_bytes!("../../assets/storybook/chess.png");
pub const TILE_PIXELS: u32 = 160;
pub const ARCADE: &[u8] = include_bytes!("../../assets/storybook/arcade.png");
pub const ARCADE_PIXELS: u32 = 128;

#[derive(Clone, Copy)]
pub enum Arcade {
    Blue,
    Red,
    Balloon,
    Orange,
    Doll,
    Bat,
    Bomb,
    Burst,
}
impl Arcade {
    pub fn origin(self) -> (u32, u32) {
        let i = self as u32;
        (i % 4 * ARCADE_PIXELS, i / 4 * ARCADE_PIXELS)
    }
}

pub(super) const CREAM: Color = Color::srgb(1.0, 0.961, 0.85);
pub(super) const INK: Color = Color::srgb(0.105, 0.215, 0.215);
pub(super) const MUTED: Color = Color::srgb(0.28, 0.36, 0.31);
pub(super) const PINE: Color = Color::srgb(0.075, 0.355, 0.32);
pub(super) const HONEY: Color = Color::srgb(0.98, 0.74, 0.32);
pub(super) const EDGE: Color = Color::srgb(0.60, 0.42, 0.23);

#[derive(Clone, Copy)]
pub enum TileArt {
    Hedge,
    Stone,
    Brick,
    Parcel,
    Target,
    Delivered,
    OpenGate,
    ClosedGate,
    Key,
}
impl TileArt {
    pub fn origin(self) -> (u32, u32) {
        let i = self as u32;
        (i % 3 * TILE_PIXELS, i / 3 * TILE_PIXELS)
    }
    pub(super) fn rect(self) -> Rect {
        let (x, y) = self.origin();
        Rect::new(
            x as f32,
            y as f32,
            (x + TILE_PIXELS) as f32,
            (y + TILE_PIXELS) as f32,
        )
    }
}

pub(super) fn cover_index(kind: GameKind) -> Option<usize> {
    Some(match kind {
        GameKind::Xiangqi => 0,
        GameKind::Go => 1,
        GameKind::Junqi => 2,
        GameKind::Chess => 3,
        GameKind::ChineseCheckers => 4,
        GameKind::Reversi => 5,
        GameKind::MazeRun => 6,
        GameKind::BombMaze => 7,
        GameKind::Sokoban => 8,
        _ => return None,
    })
}

#[derive(Resource, Clone)]
pub(super) struct StoryArt {
    pub collection: CollectionArt,
    pub blocks: blocks::BlockArt,
    pub journey: journey::JourneyArt,
    pub meadow: Handle<Image>,
    pub hedge: Handle<Image>,
    pub guide: Handle<Image>,
    rounded: Handle<Image>,
    covers: Handle<Image>,
    tiles: Handle<Image>,
    chess: Handle<Image>,
    arcade: Handle<Image>,
    pub wood: Handle<Image>,
    pub floor: Handle<Image>,
    pub walked: Handle<Image>,
}

fn texture(world: &mut World, pixels: DynamicImage) -> Handle<Image> {
    let mut image = Image::from_dynamic(pixels, true, default());
    image.sampler = ImageSampler::linear();
    world.resource_mut::<Assets<Image>>().add(image)
}
fn embedded(world: &mut World, bytes: &[u8]) -> Handle<Image> {
    texture(
        world,
        image::load_from_memory(bytes).expect("内嵌绘本素材必须可以解码"),
    )
}

/// 同一张地砖叠上小爪印标记已走过的路，离线预览也使用这张地砖。
pub fn floor_pixels(walked: bool) -> RgbaImage {
    RgbaImage::from_fn(64, 64, |x, y| {
        let (fx, fy) = (x as f32 / 64.0, y as f32 / 64.0);
        let grain = ((x * 17 + y * 31 + x * y * 3) % 9) as f32 * 0.35;
        let bevel = if y < 2 {
            7.0
        } else if y > 61 || x > 61 {
            -9.0
        } else {
            0.0
        };
        let mut rgb = [243.0, 222.0, 177.0].map(|c| (c + bevel + grain - fy * 3.0) as u8);
        if walked {
            let pad = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((fx - cx) / rx).powi(2) + ((fy - cy) / ry).powi(2) < 1.0
            };
            if pad(0.52, 0.59, 0.16, 0.115)
                || pad(0.33, 0.46, 0.056, 0.068)
                || pad(0.46, 0.39, 0.06, 0.08)
                || pad(0.61, 0.39, 0.06, 0.08)
                || pad(0.72, 0.49, 0.05, 0.065)
            {
                rgb = [183, 127, 72];
            }
        }
        Rgba([rgb[0], rgb[1], rgb[2], 255])
    })
}
impl FromWorld for StoryArt {
    fn from_world(world: &mut World) -> Self {
        let card = RgbaImage::from_fn(32, 32, |x, y| {
            let v = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - 16.0).abs() - 4.0;
            let alpha = (12.5 - v.max(Vec2::ZERO).length()).clamp(0.0, 1.0);
            Rgba([255, 255, 255, (alpha * 255.0) as u8])
        });
        let wood = RgbaImage::from_fn(432, 400, |x, y| {
            let (x, y) = (x as f32, y as f32);
            let wave = y * 0.32 + (x * 0.017 + y * 0.022).sin() * 1.9 + (x * 0.027).sin() * 0.38;
            let grain =
                wave.sin() * 1.8 + (wave * 0.34).cos() * 2.4 + (wave * 2.9 + x * 0.01).sin() * 0.8;
            let c = [245.0, 208.0, 150.0].map(|v| (v + grain - 3.0 * y / 400.0) as u8);
            let d = (Vec2::new(x + 0.5 - 216.0, y + 0.5 - 200.0).abs() - Vec2::new(208.0, 192.0))
                .max(Vec2::ZERO)
                .length();
            Rgba([c[0], c[1], c[2], ((8.5 - d).clamp(0.0, 1.0) * 255.0) as u8])
        });
        Self {
            collection: CollectionArt::new(world),
            blocks: blocks::BlockArt::new(world),
            journey: journey::JourneyArt::new(world),
            meadow: embedded(world, MEADOW),
            hedge: embedded(world, include_bytes!("../../assets/storybook/hedge.jpg")),
            guide: embedded(world, GUIDE),
            covers: embedded(world, COVERS),
            tiles: embedded(world, TILES),
            chess: embedded(world, CHESS),
            arcade: embedded(world, ARCADE),
            rounded: texture(world, card.into()),
            wood: texture(world, wood.into()),
            floor: texture(world, floor_pixels(false).into()),
            walked: texture(world, floor_pixels(true).into()),
        }
    }
}
impl StoryArt {
    pub fn picture(image: &Handle<Image>, size: Vec2) -> Sprite {
        Sprite {
            image: image.clone(),
            custom_size: Some(size),
            ..default()
        }
    }
    pub fn rounded(&self, size: Vec2, color: Color) -> Sprite {
        Sprite {
            color,
            image_mode: SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(12.0),
                ..default()
            }),
            ..Self::picture(&self.rounded, size)
        }
    }
    pub fn tile(&self, kind: TileArt, size: f32) -> Sprite {
        Sprite {
            rect: Some(kind.rect()),
            ..Self::picture(&self.tiles, Vec2::splat(size))
        }
    }
    pub fn arcade(&self, kind: Arcade, size: f32) -> Sprite {
        let (x, y) = kind.origin();
        let origin = Vec2::new(x as f32, y as f32);
        Sprite {
            rect: Some(Rect::from_corners(origin, origin + ARCADE_PIXELS as f32)),
            ..Self::picture(&self.arcade, Vec2::splat(size))
        }
    }
    pub fn star_tint(mask: u8, index: usize) -> Color {
        if mask & (1 << index) != 0 {
            Color::WHITE
        } else {
            Color::srgba(0.54, 0.62, 0.73, 0.55)
        }
    }

    pub fn challenge_star(&self, mask: u8, index: usize, size: f32) -> Sprite {
        let mut star = self.collection.token(4, size);
        star.color = Self::star_tint(mask, index);
        star
    }

    pub fn cover(&self, kind: GameKind, size: f32) -> Option<Sprite> {
        if let Some((sheet, index)) = collection::adventure_cover(kind) {
            return Some(match sheet {
                collection::Sheet::Blocks => Self::picture(&self.blocks.cover, Vec2::splat(size)),
                collection::Sheet::Journey => self.journey.actor(index, size * 0.92),
                collection::Sheet::Rally => self.collection.racer(index, size),
                collection::Sheet::Heroes => self.collection.hero(index, size),
                collection::Sheet::Roles => self.collection.role(index, size),
                collection::Sheet::Mine => self.collection.mine(index, size),
                collection::Sheet::Explorers => self.collection.explorer_art(index, size),
            });
        }
        if let Some(index) = collection::island_cover(kind) {
            return Some(self.collection.islander(index, size));
        }
        if let Some(index) = collection::token_cover(kind) {
            return Some(self.collection.token(index, size));
        }
        if let Some(index) = collection::album_slot(kind) {
            return Some(self.collection.album(index, size));
        }
        let i = cover_index(kind)?;
        let origin = Vec2::new((i % 3) as f32, (i / 3) as f32) * 192.0;
        Some(Sprite {
            rect: Some(Rect::from_corners(origin, origin + 192.0)),
            ..Self::picture(&self.covers, Vec2::splat(size))
        })
    }
    pub fn chessman(&self, piece: cozy_chess::Piece, white: bool, size: f32) -> Sprite {
        let origin = Vec2::new(piece as usize as f32, if white { 0.0 } else { 1.0 }) * 128.0;
        Sprite {
            rect: Some(Rect::from_corners(origin, origin + 128.0)),
            ..Self::picture(&self.chess, Vec2::splat(size))
        }
    }
    pub fn scene(&self, kind: GameKind, size: Vec2) -> Sprite {
        let handle = match kind {
            GameKind::Journey => return self.journey.vista(1, size),
            GameKind::Escort => return self.collection.voyage(2, size),
            GameKind::Ninja => return self.collection.workshop(0, size),
            GameKind::Knight => return self.collection.realm(0, size),
            GameKind::Mage => return self.collection.realm(1, size),
            GameKind::Dragon => return self.collection.realm(2, size),

            GameKind::BubbleBobble => &self.collection.lagoon,
            GameKind::Contra => &self.collection.jungle,
            GameKind::Tank => &self.meadow,
            GameKind::Mine => return self.collection.horizon(2, size),
            GameKind::SuperMario => return self.collection.horizon(1, size),
            GameKind::Rally => return self.collection.coast(0, size),
            GameKind::Brawl => return self.collection.coast(2, size),
            GameKind::Dive => return self.collection.voyage(0, size),
            GameKind::Glide => return self.collection.voyage(2, size),
            GameKind::Ruins => return self.collection.island(0, size),
            GameKind::Paint => return self.collection.island(1, size),
            GameKind::Spirits => return self.collection.island(2, size),
            _ if cover_index(kind).is_some() => &self.meadow,
            _ => &self.collection.desk,
        };
        let image_size = if handle == &self.meadow {
            Vec2::new(1440.0, 810.0)
        } else {
            Vec2::new(1280.0, 720.0)
        };
        let scale = (image_size.x / size.x).min(image_size.y / size.y);
        Sprite {
            rect: Some(Rect::from_center_size(image_size * 0.5, size * scale)),
            ..Self::picture(handle, size)
        }
    }
    pub fn backdrop(&self, commands: &mut Commands, kind: GameKind, width: f32) {
        commands.spawn((
            self.scene(kind, Vec2::new(width, 540.0)),
            Transform::from_xyz(0.0, 0.0, -10.0),
            GameEntity,
        ));
    }
    pub fn plaque(
        &self,
        commands: &mut Commands,
        pos: Vec2,
        size: Vec2,
        color: Color,
        edge: Color,
        z: f32,
    ) -> Entity {
        let id = commands
            .spawn((
                self.rounded(size, edge),
                Transform::from_translation(pos.extend(z)),
                GameEntity,
            ))
            .id();
        commands.spawn((
            self.rounded(size - Vec2::new(3.0, 4.0), color),
            Transform::from_xyz(0.0, 0.8, 0.05),
            ChildOf(id),
            GameEntity,
        ));
        id
    }
    pub fn grid_tray(
        &self,
        commands: &mut Commands,
        grid: &super::puzzle::grid::GridLayout,
        fill: Color,
    ) {
        let center = (grid.origin + grid.cell_center(grid.cols - 1, grid.rows - 1)) * 0.5;
        self.plaque(
            commands,
            center,
            grid.total_size() + Vec2::splat(12.0),
            fill,
            EDGE,
            -1.2,
        );
    }
    /// 纵向街机共用右侧计分牌，战场和标记保留各自的坐标系。
    pub fn arcade_panel(
        &self,
        commands: &mut Commands,
        font: &UiFont,
        root: Entity,
        kind: GameKind,
    ) {
        for (pos, size, fill, edge) in [
            (Vec2::new(236.0, 229.0), Vec2::new(216.0, 48.0), PINE, INK),
            (Vec2::new(236.0, 49.0), Vec2::new(216.0, 275.0), CREAM, EDGE),
        ] {
            let panel = self.plaque(commands, pos, size, fill, edge, 0.0);
            commands.entity(panel).insert(ChildOf(root));
        }
        if let Some(cover) = self.cover(kind, 45.0) {
            commands.spawn((
                cover,
                Transform::from_xyz(157.0, 229.0, 0.4),
                GameEntity,
                ChildOf(root),
            ));
        }
        hud_text_anchored(
            commands,
            font,
            root,
            kind.short_title(),
            Vec2::new(188.0, 229.0),
            23.0,
            CREAM,
            Anchor::CENTER_LEFT,
            (),
        );
    }
    pub fn arcade_row(
        &self,
        commands: &mut Commands,
        font: &UiFont,
        root: Entity,
        i: usize,
        label: &str,
        marker: impl Bundle,
    ) {
        let y = 156.0 - i as f32 * 34.0;
        hud_text_anchored(
            commands,
            font,
            root,
            label,
            Vec2::new(147.0, y),
            17.0,
            MUTED,
            Anchor::CENTER_LEFT,
            (),
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(323.0, y),
            20.0,
            INK,
            Anchor::CENTER_RIGHT,
            marker,
        );
    }
    pub fn arcade_controls(
        &self,
        commands: &mut Commands,
        font: &UiFont,
        root: Entity,
        bindings: &PlayerBindings,
        last_line: &str,
    ) {
        let movement = [
            InputAction::Up,
            InputAction::Left,
            InputAction::Down,
            InputAction::Right,
        ]
        .map(|action| bindings.binding(action).keyboard.label())
        .join(" ");
        let key = bindings.binding(InputAction::Primary).keyboard.label();
        let content = format!(
            "{movement}　移动
{key}　发射
{last_line}"
        );
        // 自定义方向键可能包含较长的修饰键名。
        let width = content
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| if c.is_ascii() { 0.6 } else { 1.0 })
                    .sum::<f32>()
            })
            .fold(1.0, f32::max);
        let panel = self.plaque(
            commands,
            Vec2::new(236.0, -166.0),
            Vec2::new(216.0, 107.0),
            CREAM,
            EDGE,
            0.0,
        );
        commands.entity(panel).insert(ChildOf(root));
        hud_text_anchored(
            commands,
            font,
            root,
            &content,
            Vec2::new(148.0, -127.0),
            (180.0 / width).min(16.0),
            PINE,
            Anchor::TOP_LEFT,
            (),
        );
    }
    pub fn map_hud(
        &self,
        commands: &mut Commands,
        font: &UiFont,
        root: Entity,
        kind: GameKind,
        (info, stats, message): (impl Bundle, impl Bundle, impl Bundle),
    ) {
        let status_width = match kind {
            GameKind::BombMaze => 214.0,
            _ => 325.0,
        };
        for (pos, size, color, edge) in [
            (
                Vec2::new(-242.0, 234.0),
                Vec2::new(196.0, 45.0),
                CREAM,
                EDGE,
            ),
            (
                Vec2::new(340.0 - status_width * 0.5, 234.0),
                Vec2::new(status_width, 40.0),
                PINE,
                INK,
            ),
            (Vec2::new(0.0, -237.0), Vec2::new(680.0, 40.0), CREAM, EDGE),
        ] {
            let id = self.plaque(commands, pos, size, color, edge, 0.0);
            commands.entity(id).insert(ChildOf(root));
        }
        let clock = Vec2::new(362.0 - status_width, 234.0);
        commands.spawn((
            self.rounded(Vec2::splat(21.0), HONEY),
            Transform::from_translation(clock.extend(0.3)),
            ChildOf(root),
            GameEntity,
        ));
        for (delta, dimensions) in [
            (Vec2::new(0.0, 2.6), Vec2::new(1.8, 6.5)),
            (Vec2::new(2.1, -0.1), Vec2::new(5.5, 1.8)),
        ] {
            commands.spawn((
                Sprite::from_color(INK, dimensions),
                Transform::from_translation((clock + delta).extend(0.4)),
                ChildOf(root),
                GameEntity,
            ));
        }
        if let Some(icon) = self.cover(kind, 45.0) {
            commands.spawn((
                icon,
                Transform::from_xyz(-312.0, 235.0, 0.6),
                ChildOf(root),
                GameEntity,
            ));
        }
        hud_text_anchored(
            commands,
            font,
            root,
            kind.short_title(),
            Vec2::new(-281.0, 235.0),
            24.0,
            INK,
            Anchor::CENTER_LEFT,
            (),
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(323.0, 234.0),
            18.0,
            CREAM,
            Anchor::CENTER_RIGHT,
            info,
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(-325.0, -237.0),
            15.0,
            MUTED,
            Anchor::CENTER_LEFT,
            stats,
        );
        hud_text_anchored(
            commands,
            font,
            root,
            "",
            Vec2::new(325.0, -237.0),
            17.0,
            PINE,
            Anchor::CENTER_RIGHT,
            message,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::GenericImageView;

    #[test]
    fn every_illustrated_frame_has_ink_and_a_transparent_gutter() {
        for (bytes, cols, rows, cell) in [
            (COVERS, 3, 3, 192),
            (TILES, 3, 3, TILE_PIXELS),
            (CHESS, 6, 2, 128),
            (ARCADE, 4, 2, ARCADE_PIXELS),
        ] {
            let sheet = image::load_from_memory(bytes).unwrap().into_rgba8();
            assert_eq!(sheet.dimensions(), (cols * cell, rows * cell));
            for y in 0..rows {
                for x in 0..cols {
                    let tile = sheet.view(x * cell, y * cell, cell, cell);
                    assert_eq!(tile.get_pixel(0, 0)[3], 0);
                    assert!(
                        tile.pixels().filter(|(_, _, p)| p[3] > 128).count()
                            > (cell * cell / 8) as usize
                    );
                }
            }
        }
    }
}
