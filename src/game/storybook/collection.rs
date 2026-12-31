//! 手工桌、街机远景和游戏图集。格子编号同时供游戏与离线预览使用。
use super::{StoryArt, embedded, texture};
use crate::game::model::GameKind;
use bevy::asset::uuid_handle;
use bevy::image::ImageSampler;
use bevy::prelude::*;

pub const ROLES: &[u8] = include_bytes!("../../../assets/storybook/collection/roles.png");
pub const VEHICLES: &[u8] = include_bytes!("../../../assets/storybook/collection/vehicles.png");
pub const PLATFORM: &[u8] = include_bytes!("../../../assets/storybook/collection/platform.png");
pub const RANGERS: &[u8] = include_bytes!("../../../assets/storybook/collection/rangers.png");
pub const TOKENS: &[u8] = include_bytes!("../../../assets/storybook/collection/tokens.png");
const ALBUMS: &[u8] = include_bytes!("../../../assets/storybook/collection/albums.png");

// 角色会由开局、刷怪、复活等系统分别生成。固定图集句柄让所有入口共用一份材质。
const VEHICLE_SHEET: Handle<Image> = uuid_handle!("d79f949b-f908-4c5d-9bd7-f0420e41adb9");
const EXPLORER_SHEET: Handle<Image> = uuid_handle!("989fe5e2-9523-48c1-81b2-87839caf7477");
const RANGER_SHEET: Handle<Image> = uuid_handle!("27d8ab80-76ef-4038-9975-f72a8b78028e");

fn load_actor_sheet(world: &mut World, handle: Handle<Image>, bytes: &[u8]) {
    let mut image = Image::from_dynamic(
        image::load_from_memory(bytes).expect("内嵌角色图集可以解码"),
        true,
        default(),
    );
    image.sampler = ImageSampler::linear();
    world
        .resource_mut::<Assets<Image>>()
        .insert(handle.id(), image)
        .expect("UUID 图集句柄可用");
}
pub const TOKEN_NAMES: [&str; 24] = [
    "草莓", "花", "枫叶", "蝴蝶", "星", "橡果", "蘑菇", "贝壳", "龟", "月", "葡萄", "鱼", "日",
    "云", "雨", "雪", "风车", "火", "浪", "山", "船", "伞", "灯", "书",
];
pub fn role_frame(index: usize) -> Rect {
    let x = [0., 313., 630., 935., 1261.];
    let y = [0., 303., 613., 930., 1247.];
    let (col, row) = (index % 4, index / 4);
    Rect::new(x[col], y[row], x[col + 1], y[row + 1])
}
pub fn frame(index: usize, cols: u32, pixels: u32) -> Rect {
    let start = Vec2::new(
        (index as u32 % cols * pixels) as f32,
        (index as u32 / cols * pixels) as f32,
    );
    Rect::from_corners(start, start + pixels as f32)
}
#[derive(Clone, Copy)]
pub(in crate::game) enum ActivityTool {
    DarkBulb,
    LitBulb,
    Weight,
    Ring,
    Watch,
    Press,
}
impl ActivityTool {
    pub fn rect(self) -> Rect {
        let mut area = frame(self as usize, 3, 128);
        if matches!(self, Self::Ring) {
            area.min.y += 24.0;
            area.max.y -= 24.0;
        }
        area
    }
}
pub(super) fn album_slot(kind: GameKind) -> Option<usize> {
    use GameKind::*;
    Some(match kind {
        Tank => 0,
        SuperMario => 2,
        Contra => 3,
        BubbleBobble => 4,
        MemoryMatch => 5,
        Schulte => 6,
        Stroop => 7,
        Sudoku => 8,
        Sliding => 9,
        LinkUp => 10,
        Simon => 11,
        SpotDiff => 12,
        Pattern => 13,
        FlashGrid => 14,
        Mirror => 15,
        GoNoGo => 16,
        Balance => 17,
        Hanoi => 18,
        LightsOut => 19,
        Coding => 20,
        Rotation => 21,
        Detective => 22,
        _ => return None,
    })
}

pub(super) fn token_cover(kind: GameKind) -> Option<usize> {
    use GameKind::*;
    Some(match kind {
        StarTrail => 8,
        Pipes => 14,
        Shells => 7,
        FishFocus => 11,
        FruitSort => 0,
        Shadows => 3,
        _ => return None,
    })
}

#[derive(Clone, Copy)]
pub(super) enum Sheet {
    Journey,
    Blocks,
    Rally,
    Mine,
    Explorers,
    Roles,
    Heroes,
}

pub(super) fn adventure_cover(kind: GameKind) -> Option<(Sheet, usize)> {
    Some(match kind {
        GameKind::Journey => (Sheet::Journey, 0),
        GameKind::Blocks => (Sheet::Blocks, 0),
        GameKind::Rally => (Sheet::Rally, 6),
        GameKind::Escort => (Sheet::Roles, 0),
        GameKind::Ninja => (Sheet::Roles, 4),
        GameKind::Knight => (Sheet::Heroes, 0),
        GameKind::Mage => (Sheet::Heroes, 4),
        GameKind::Dragon => (Sheet::Heroes, 10),

        GameKind::Mine => (Sheet::Mine, 0),
        GameKind::Brawl => (Sheet::Explorers, 1),
        GameKind::Dive => (Sheet::Explorers, 4),
        GameKind::Glide => (Sheet::Explorers, 9),
        _ => return None,
    })
}

pub(super) fn island_cover(kind: GameKind) -> Option<usize> {
    match kind {
        GameKind::Ruins => Some(8),
        GameKind::Spirits => Some(1),
        GameKind::Paint => Some(15),
        _ => None,
    }
}

#[derive(Clone)]
pub(in crate::game) struct CollectionArt {
    forms: Handle<Image>,
    lights: Handle<Image>,
    albums: Handle<Image>,
    tokens: Handle<Image>,
    mine: Handle<Image>,
    voyages: Handle<Image>,
    islanders: Handle<Image>,
    islands: Handle<Image>,
    explorers: Handle<Image>,
    fleet: Handle<Image>,
    coasts: Handle<Image>,
    tools: Handle<Image>,
    cards: [Handle<Image>; 3],
    pub desk: Handle<Image>,
    heroes: Handle<Image>,
    realms: Handle<Image>,
    roles: Handle<Image>,
    workshops: Handle<Image>,
    pub lagoon: Handle<Image>,
    pub jungle: Handle<Image>,
    earth: Handle<Image>,
    pub cliff: Handle<Image>,
    horizons: Handle<Image>,
}
impl CollectionArt {
    pub(super) fn new(world: &mut World) -> Self {
        for (handle, bytes) in [
            (VEHICLE_SHEET, VEHICLES),
            (EXPLORER_SHEET, PLATFORM),
            (RANGER_SHEET, RANGERS),
        ] {
            load_actor_sheet(world, handle, bytes);
        }
        Self {
            forms: texture(world, form_sheet().into()),
            lights: texture(world, light_sheet().into()),
            tools: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/tools.png"),
            ),
            cards: std::array::from_fn(|state| texture(world, card_paper(state).into())),
            albums: embedded(world, ALBUMS),
            tokens: embedded(world, TOKENS),
            mine: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/mine.png"),
            ),
            voyages: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/voyages.png"),
            ),
            explorers: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/explorers.png"),
            ),
            fleet: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/fleet.png"),
            ),
            coasts: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/coasts.png"),
            ),

            islanders: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/islanders.png"),
            ),
            islands: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/islands.png"),
            ),
            desk: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/atelier.jpg"),
            ),
            heroes: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/heroes.png"),
            ),
            realms: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/realms.png"),
            ),
            roles: embedded(world, ROLES),
            workshops: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/workshops.png"),
            ),
            lagoon: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/lagoon.jpg"),
            ),
            jungle: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/jungle.jpg"),
            ),
            cliff: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/cliff.jpg"),
            ),
            earth: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/earth.jpg"),
            ),
            horizons: embedded(
                world,
                include_bytes!("../../../assets/storybook/collection/horizons.jpg"),
            ),
        }
    }
    fn sticker(
        image: &Handle<Image>,
        index: usize,
        columns: u32,
        pixels: u32,
        size: Vec2,
    ) -> Sprite {
        Sprite {
            rect: Some(frame(index, columns, pixels)),
            ..StoryArt::picture(image, size)
        }
    }
    pub fn tool(&self, kind: ActivityTool, size: Vec2) -> Sprite {
        Sprite {
            rect: Some(kind.rect()),
            ..StoryArt::picture(&self.tools, size)
        }
    }
    pub fn card(&self, state: usize, size: f32) -> Sprite {
        StoryArt::picture(&self.cards[state], Vec2::splat(size))
    }
    pub fn form(&self, index: usize, size: Vec2, color: Color) -> Sprite {
        Sprite {
            color,
            ..Self::sticker(&self.forms, index, 8, 80, size)
        }
    }
    pub fn light(&self, kind: Light, size: Vec2, color: Color) -> Sprite {
        Sprite {
            color,
            ..Self::sticker(&self.lights, kind as usize, 4, 160, size)
        }
    }
    pub fn album(&self, index: usize, size: f32) -> Sprite {
        Self::sticker(&self.albums, index, 6, 160, Vec2::splat(size))
    }
    pub fn token(&self, index: usize, size: f32) -> Sprite {
        Self::sticker(&self.tokens, index, 6, 120, Vec2::splat(size))
    }
    pub fn mine(&self, index: usize, size: f32) -> Sprite {
        let mut rect = frame(index, 3, 512);
        if index == 1 {
            rect.max.x = 1055.;
        }
        if index == 2 {
            rect.min.x = 1060.;
        }
        Sprite {
            rect: Some(rect),
            ..StoryArt::picture(&self.mine, Vec2::splat(size))
        }
    }
    pub fn hero(&self, index: usize, size: f32) -> Sprite {
        let x = [0., 313., 628., 935., 1254.];
        let y = [0., 303., 626., 948., 1254.];
        let (col, row) = (index % 4, index / 4);
        Sprite {
            rect: Some(Rect::new(x[col], y[row], x[col + 1], y[row + 1])),
            ..StoryArt::picture(&self.heroes, Vec2::splat(size))
        }
    }
    pub fn realm(&self, index: usize, size: Vec2) -> Sprite {
        Self::landscape(&self.realms, index, size)
    }
    pub fn role(&self, index: usize, size: f32) -> Sprite {
        Sprite {
            rect: Some(role_frame(index)),
            ..StoryArt::picture(&self.roles, Vec2::splat(size))
        }
    }
    pub fn workshop(&self, index: usize, size: Vec2) -> Sprite {
        Self::landscape(&self.workshops, index, size)
    }
    pub fn voyage(&self, index: usize, size: Vec2) -> Sprite {
        Self::landscape(&self.voyages, index, size)
    }
    pub fn islander(&self, index: usize, size: f32) -> Sprite {
        // 各行的分隔线略有偏移，避开相邻格子的剑尖、龙角等。
        let row = index / 4;
        let col = index % 4;
        let x = [
            [0., 307., 623., 937., 1254.],
            [0., 309., 622., 940., 1254.],
            [0., 327., 635., 937., 1254.],
            [0., 309., 629., 932., 1254.],
        ][row];
        let y = [0., 306., 613., 930., 1254.];
        Sprite {
            rect: Some(Rect::new(x[col], y[row], x[col + 1], y[row + 1])),
            ..StoryArt::picture(&self.islanders, Vec2::splat(size))
        }
    }
    pub fn explorer_art(&self, index: usize, size: f32) -> Sprite {
        let row = index / 4;
        let col = index % 4;
        let x = [0., 313., 631., 935., 1254.];
        let y = [0., 314., 631., 945., 1254.];
        Sprite {
            rect: Some(Rect::new(x[col], y[row], x[col + 1], y[row + 1])),
            ..StoryArt::picture(&self.explorers, Vec2::splat(size))
        }
    }
    pub fn racer(&self, index: usize, size: f32) -> Sprite {
        let mut rect = frame(index, 3, 418);
        if index == 1 {
            rect.max.x = 807.;
        }
        if index == 2 {
            rect.min.x = 810.;
        }
        Sprite {
            rect: Some(rect),
            ..StoryArt::picture(&self.fleet, Vec2::splat(size))
        }
    }
    pub fn island(&self, index: usize, size: Vec2) -> Sprite {
        Self::landscape(&self.islands, index, size)
    }
    pub fn coast(&self, index: usize, size: Vec2) -> Sprite {
        Self::landscape(&self.coasts, index, size)
    }
    fn landscape(sheet: &Handle<Image>, index: usize, size: Vec2) -> Sprite {
        let origin = Vec2::new((index % 2) as f32 * 836., (index / 2) as f32 * 471.);
        Sprite {
            rect: Some(Rect::from_corners(
                origin + 2.,
                origin + Vec2::new(834., 468.),
            )),
            ..StoryArt::picture(sheet, size)
        }
    }
    pub fn vehicle(index: usize, size: Vec2) -> Sprite {
        Self::sticker(&VEHICLE_SHEET, index, 4, 128, size)
    }
    pub fn explorer(index: usize, size: Vec2) -> Sprite {
        Self::sticker(&EXPLORER_SHEET, index, 4, 128, size)
    }
    pub fn ranger(index: usize, size: Vec2) -> Sprite {
        Self::sticker(&RANGER_SHEET, index, 4, 128, size)
    }
    pub fn terrain(&self, column: i32, surface: bool, size: Vec2) -> Sprite {
        let x = column.rem_euclid(4) as f32 * 160.0;
        Sprite {
            rect: Some(Rect::new(
                x,
                if surface { 0.0 } else { 48.0 },
                x + 160.0,
                160.0,
            )),
            ..StoryArt::picture(&self.earth, size)
        }
    }
    pub fn horizon(&self, level: u8, size: Vec2) -> Sprite {
        let i = usize::from(level.clamp(1, 4) - 1);
        let origin = Vec2::new((i % 2) as f32 * 768.0, (i / 2) as f32 * 432.0);
        Sprite {
            rect: Some(Rect::from_corners(origin, origin + Vec2::new(768.0, 432.0))),
            ..StoryArt::picture(&self.horizons, size)
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::game) enum Light {
    Glow,
    Ring,
    Arc,
    Spark,
}

// 只生成一次白色透明蒙版。剑弧朝右，环的亮边直径是精灵尺寸的 80%。
fn light_sheet() -> image::RgbaImage {
    image::RgbaImage::from_fn(4 * 160, 160, |x, y| {
        let u = ((x % 160) as f32 + 0.5) / 80. - 1.;
        let v = (y as f32 + 0.5) / 80. - 1.;
        let r = u.hypot(v);
        let glow = (1. - r).max(0.).powi(3);
        let edge = (r - 0.8).abs();
        let alpha = match x / 160 {
            0 => glow * 1.45,
            1 => (1. - edge * 50.).max(0.) + 0.52 * (1. - edge * 5.).max(0.).powi(3),
            2 => {
                let taper = (u + 0.28).max(0.);
                (taper - edge * 12.).max(0.) + 0.4 * taper * (1. - edge * 5.).max(0.)
            }
            _ => glow + (1. - r - 18. * (u * v).abs()).max(0.) * 1.8,
        };
        image::Rgba([255, 255, 255, (255. * alpha) as u8])
    })
}

// 同一剪纸轮廓用于题面和答案。色相来自题目，细微明暗差也保留在同一纹理上。
fn form_sheet() -> image::RgbaImage {
    image::RgbaImage::from_fn(8 * 80, 80, |x, y| {
        let kind = x / 80;
        let u = ((x % 80) as f32 + 0.5) / 40.0 - 1.0;
        let v = (y as f32 + 0.5) / 40.0 - 1.0;
        let r = (u * u + v * v).sqrt();
        let box_distance = |w: f32, h: f32| (u.abs() - w).max(v.abs() - h);
        let d = match kind {
            0 => box_distance(0.82, 0.82),
            1 => box_distance(0.28, 0.87).min(box_distance(0.87, 0.28)),
            2 => box_distance(0.91, 0.30),
            3 => box_distance(0.30, 0.91),
            4 => (r - 0.87).max(0.50 - r),
            5 => (u.abs() - (v + 0.90) * 0.53).max(v - 0.78),
            6 => r - 0.87,
            _ => u.abs() + v.abs() - 0.93,
        };
        let alpha = ((0.014 - d) * 40.0).clamp(0.0, 1.0);
        let grain = ((x * 13 + y * 31 + x * y) % 11) as f32;
        let light = if d > -0.052 {
            172.0
        } else {
            240.0 - 7.0 * v - 3.0 * u + 0.55 * grain
        };
        image::Rgba([light as u8, light as u8, light as u8, (255.0 * alpha) as u8])
    })
}

/// 翻牌、配对和离线预览使用同一套纸牌底纹。
pub fn card_paper(state: usize) -> image::RgbaImage {
    let (paper, edge) = match state {
        0 => ([37, 105, 88], [107, 77, 42]),
        1 => ([255, 242, 208], [157, 114, 67]),
        _ => ([210, 238, 195], [49, 114, 77]),
    };
    image::RgbaImage::from_fn(128, 128, |x, y| {
        let v = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - 64.0).abs() - 52.0;
        let d = v.max(Vec2::ZERO).length() + v.max_element().min(0.0) - 11.0;
        let grain = ((x * 7 + y * 11 + x * y) % 5) as i16 - 2;
        let mut rgb = if d > -3.0 { edge } else { paper };
        if state == 0 && (-8.0..-6.5).contains(&d) {
            rgb = [192, 170, 111];
        }
        let [r, g, b] = rgb.map(|c: i16| (c + grain).clamp(0, 255) as u8);
        image::Rgba([r, g, b, ((0.5 - d).clamp(0.0, 1.0) * 255.0) as u8])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::GenericImageView;
    use std::collections::HashSet;

    #[test]
    fn every_game_has_its_own_cover() {
        let slots: HashSet<_> = GameKind::ALL
            .iter()
            .map(|&kind| {
                match (
                    super::super::cover_index(kind),
                    album_slot(kind),
                    token_cover(kind),
                    adventure_cover(kind),
                    island_cover(kind),
                ) {
                    (Some(slot), None, None, None, None) => (0, slot),
                    (None, Some(slot), None, None, None) if slot < 23 => (1, slot),
                    (None, None, Some(slot), None, None) if slot < TOKEN_NAMES.len() => (2, slot),
                    (None, None, None, Some((sheet, slot)), None) => (5 + sheet as usize, slot),
                    (None, None, None, None, Some(slot @ 0..16)) => (4, slot),
                    _ => panic!("封面映射有误 {kind:?}"),
                }
            })
            .collect();
        assert_eq!(slots.len(), GameKind::ALL.len());
    }

    #[test]
    fn the_playable_atlas_frames_are_distinct_cutouts() {
        for (bytes, cols, n, size) in [
            (ALBUMS, 6, 24u32, 160),
            (TOKENS, 6, 24, 120),
            (VEHICLES, 4, 12, 128),
            (PLATFORM, 4, 13, 128),
            (RANGERS, 4, 12, 128),
            (
                include_bytes!("../../../assets/storybook/collection/tools.png").as_slice(),
                3,
                6,
                128,
            ),
        ] {
            let sheet = image::load_from_memory(bytes).unwrap().into_rgba8();
            assert_eq!(sheet.dimensions(), (cols * size, n.div_ceil(cols) * size));
            let mut seen = HashSet::new();
            for i in 0..n {
                let tile = sheet.view(i % cols * size, i / cols * size, size, size);
                assert_eq!(tile.get_pixel(0, 0)[3], 0);
                assert!(
                    tile.pixels().filter(|(_, _, p)| p[3] > 128).count()
                        > (size * size / 12) as usize
                );
                assert!(seen.insert(tile.to_image().into_raw()));
            }
        }
    }
}
