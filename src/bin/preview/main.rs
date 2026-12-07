//! 离线精灵预览工具：把游戏使用的像素精灵或绘本图集输出为 PNG，无需运行 Bevy。
//!
//! 用法：
//! ```text
//! cargo run --bin preview                      # 渲染全部已收录的精灵和魂斗罗场景
//! cargo run --bin preview -- contra player     # 单个精灵：x8 放大图 + 实机尺寸图
//! cargo run --bin preview -- contra scene      # 实战场景拼图（贴游戏背景色）
//! cargo run --bin preview -- compare a.png b.png out.png   # 与参考图并排
//! ```
//! 产物写到 `preview_out/`。`*_x8.png` 看清像素；`*_real.png` 按游戏实际缩放(1.333×)
//! 采样再放大，暴露"细腿/碎高光在小尺寸糊成一坨"的问题。

mod raster;

use std::fs;

use bevy::color::Color;
use bevy::math::Vec2;

use baogames::common::constants::{ARENA_W, WINDOW_W};
use baogames::common::sprite_def::SpriteDef;
use baogames::game::space_shooter::sprites as ss;
use baogames::game::tank::sprites as ts;

use baogames::game::storybook::{self, Arcade, TileArt, collection};
use image::{
    RgbaImage,
    imageops::{self, FilterType},
};

use raster::{Canvas, View, sprite_bbox};

const OUT_DIR: &str = "preview_out";
/// 逻辑单位 → 屏幕像素的实机缩放比（相机 AutoMin 等比放大）。
const REAL_SCALE: f32 = WINDOW_W as f32 / ARENA_W;
/// 单精灵预览的放大倍率。
const X8: f32 = 8.0;
/// 实机图采样后为肉眼可见再做的整数放大。
const REAL_ZOOM: u32 = 8;

fn main() {
    fs::create_dir_all(OUT_DIR).expect("创建 preview_out 失败");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let argv: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    match argv.as_slice() {
        [] => {
            for (game, _) in ROSTERS {
                render_all(game);
            }
        }
        ["contra", "scene"] => render_contra_scene(),
        [game, "all"] => render_all(game),
        [game, name] => render_named(game, name),
        ["compare", a, b, out] => compare(a, b, out),
        _ => eprintln!("参数无法识别，见文件头用法说明"),
    }
}

const ROSTERS: &[(&str, &[&str])] = &[
    (
        "contra",
        &[
            "player", "prone", "flip", "soldier", "sniper", "jumper", "heavy", "gunner", "falcon",
            "boss",
        ],
    ),
    (
        "tank",
        &[
            "p1", "p2", "basic", "fast", "power", "armor", "brick", "steel", "water", "bush",
            "ice", "base", "star", "grenade", "helmet", "onelife", "clock", "shovel",
        ],
    ),
    (
        "space",
        &[
            "player", "scout", "sniper", "bomber", "carrier", "boss", "powerup",
        ],
    ),
    (
        "bomb",
        &[
            "player1", "player2", "balloom", "oneal", "doll", "kondoria", "bomb", "hard", "soft",
            "flame", "exit",
        ],
    ),
    ("memory", &["back", "face", "matched"]),
    (
        "soko",
        &["wall", "floor", "goal", "box", "boxdone", "player"],
    ),
];

fn render_all(game: &str) {
    if let Some((_, names)) = ROSTERS.iter().find(|(group, _)| *group == game) {
        for name in *names {
            render_named(game, name);
        }
        if game == "contra" {
            render_contra_scene();
        }
    } else {
        eprintln!("未知游戏 {game}");
    }
}

fn tank_sprite(name: &str) -> Option<&'static SpriteDef> {
    Some(match name {
        "steel" => &ts::STEEL_TILE,
        "water" => &ts::WATER_TILE,
        "ice" => &ts::ICE_TILE,
        "base" => &ts::BASE_EAGLE,
        "star" => &ts::PU_STAR,
        "grenade" => &ts::PU_GRENADE,
        "helmet" => &ts::PU_HELMET,
        "onelife" => &ts::PU_TANK,
        "clock" => &ts::PU_CLOCK,
        "shovel" => &ts::PU_SHOVEL,
        _ => return None,
    })
}

fn painted_sprite(game: &str, name: &str) -> Option<(RgbaImage, Vec2)> {
    let crop = |bytes: &[u8], (x, y): (u32, u32), size: u32| {
        image::load_from_memory(bytes)
            .expect("内嵌图集可以解码")
            .crop_imm(x, y, size, size)
            .into_rgba8()
    };
    let tile = |t: TileArt| crop(storybook::TILES, t.origin(), storybook::TILE_PIXELS);
    let actor = |a: Arcade| crop(storybook::ARCADE, a.origin(), storybook::ARCADE_PIXELS);
    let frame = |bytes, index: usize, cols, pixels| {
        let r = collection::frame(index, cols, pixels);
        crop(bytes, (r.min.x as u32, r.min.y as u32), pixels)
    };
    let square = |img, size| (img, Vec2::splat(size));
    let vehicle = |i| frame(collection::VEHICLES, i, 4, 128);
    let ranger = |i| frame(collection::RANGERS, i, 4, 128);
    let (image, world_size) = match (game, name) {
        ("soko", "floor") => (storybook::floor_pixels(false), 40.0),
        ("soko", "player") => (
            image::load_from_memory(storybook::GUIDE)
                .expect("向导插画")
                .into_rgba8(),
            32.8,
        ),
        ("soko", "wall") => (tile(TileArt::Stone), 40.0),
        ("soko", "goal") => (tile(TileArt::Target), 31.2),
        ("soko", "box") => (tile(TileArt::Parcel), 34.8),
        ("soko", "boxdone" | "done") => (tile(TileArt::Delivered), 34.8),
        ("bomb", "player1" | "p1") => (actor(Arcade::Blue), 29.0),
        ("bomb", "player2" | "p2") => (actor(Arcade::Red), 29.0),
        ("bomb", "balloom") => (actor(Arcade::Balloon), 27.0),
        ("bomb", "oneal") => (actor(Arcade::Orange), 27.0),
        ("bomb", "doll") => (actor(Arcade::Doll), 27.0),
        ("bomb", "kondoria") => (actor(Arcade::Bat), 27.0),
        ("bomb", "bomb") => (actor(Arcade::Bomb), 28.0),
        ("bomb", "flame") => (actor(Arcade::Burst), 32.0),
        ("bomb", "hard") => (tile(TileArt::Stone), 36.5),
        ("bomb", "soft") => (tile(TileArt::Brick), 35.4),
        ("bomb", "exit") => (tile(TileArt::OpenGate), 34.0),
        ("tank", "p1" | "player1") => (vehicle(0), 33.0),
        ("tank", "p2" | "player2") => (vehicle(1), 33.0),
        ("tank", "basic") => (vehicle(2), 33.0),
        ("tank", "fast") => (vehicle(3), 33.0),
        ("tank", "power") => (vehicle(4), 33.0),
        ("tank", "armor") => (vehicle(5), 33.0),
        ("tank", "brick") => (tile(TileArt::Brick), 16.4),
        ("tank", "bush") => (tile(TileArt::Hedge), 32.0),
        ("space", "player" | "ship") => (vehicle(6), ss::SHIP_PLAYER.size.y + 3.0),
        ("space", name) => {
            let (i, size) = match name {
                "scout" => (7, ss::ENEMY_SCOUT.size),
                "sniper" => (8, ss::ENEMY_SNIPER.size),
                "bomber" => (9, ss::ENEMY_BOMBER.size),
                "carrier" => (10, ss::ENEMY_CARRIER.size),
                "boss" => (11, ss::ENEMY_BOSS.size),
                _ => return None,
            };
            return Some((imageops::flip_vertical(&vehicle(i)), size));
        }
        ("contra", "player" | "bill") => (ranger(0), 34.0),
        ("contra", "prone") => return Some((ranger(2), Vec2::new(33.0, 14.0 * 2.1))),
        ("contra", "flip") => (ranger(3), 32.0),
        ("contra", "soldier") => (ranger(4), 30.0),
        ("contra", "sniper") => (ranger(5), 30.0),
        ("contra", "jumper") => (ranger(6), 30.0),
        ("contra", "heavy") => (ranger(7), 30.0),
        ("contra", "gunner") => (ranger(8), 30.0),
        ("contra", "falcon") => (ranger(9), 32.0),
        ("contra", "boss") => return Some((ranger(10), Vec2::new(220.0, 240.0))),
        ("memory", "back" | "face" | "matched" | "done") => {
            let back = name == "back";
            let state = if back {
                0
            } else if name == "face" {
                1
            } else {
                2
            };
            let mut card = collection::card_paper(state);
            let icon = frame(collection::TOKENS, if back { 2 } else { 0 }, 6, 120);
            let n = if back { 64 } else { 82 };
            imageops::overlay(
                &mut card,
                &imageops::resize(&icon, n, n, FilterType::Lanczos3),
                i64::from(128 - n) / 2,
                if back { 32 } else { 10 },
            );
            (card, 66.0)
        }
        _ => return None,
    };
    Some(square(image, world_size))
}

fn render_named(game: &str, name: &str) {
    let stem = format!("{game}_{name}");
    if let Some((image, size)) = painted_sprite(game, name) {
        let bitmap = |scale: f32| {
            imageops::resize(
                &image,
                (size.x * scale).round() as u32,
                (size.y * scale).round() as u32,
                FilterType::Lanczos3,
            )
        };
        bitmap(X8)
            .save(format!("{OUT_DIR}/{stem}_x8.png"))
            .expect("精灵预览可写入");
        let real = bitmap(REAL_SCALE);
        imageops::resize(
            &real,
            real.width() * REAL_ZOOM,
            real.height() * REAL_ZOOM,
            FilterType::Nearest,
        )
        .save(format!("{OUT_DIR}/{stem}_real.png"))
        .expect("实机尺寸预览可写入");
    } else if game == "tank"
        && let Some(def) = tank_sprite(name)
    {
        render_sprite(&stem, def, Color::srgb(0.10, 0.10, 0.13));
    } else if (game, name) == ("space", "powerup") {
        render_sprite(&stem, &ss::POWERUP_P, Color::srgb(0.03, 0.05, 0.10));
    } else {
        eprintln!("未知 {game} 精灵 {name}");
    }
}

/// 单精灵的放大图和实机尺寸图。
fn render_sprite(stem: &str, def: &SpriteDef, bg: Color) {
    let pad = 3.0;
    let bb = sprite_bbox(def);
    let view = View {
        min_x: bb.min_x - pad,
        min_y: bb.min_y - pad,
        max_x: bb.max_x + pad,
        max_y: bb.max_y + pad,
    };

    let mut big = Canvas::new(view, X8, bg);
    big.draw_sprite(def, Vec2::ZERO);
    big.save(&format!("{OUT_DIR}/{stem}_x8.png"), 1);

    let mut real = Canvas::new(view, REAL_SCALE, bg);
    real.draw_sprite(def, Vec2::ZERO);
    real.save(&format!("{OUT_DIR}/{stem}_real.png"), REAL_ZOOM);

    println!("✓ {stem}: 包络 {:.0}×{:.0}，实机约 {:.0}px 宽", def.size.x, def.size.y, def.size.x * REAL_SCALE);
}

/// 同一组角色分别在两种采样密度绘制，脚底与地面齐平。
fn render_contra_scene() {
    let background = image::load_from_memory(include_bytes!(
        "../../../assets/storybook/collection/jungle.jpg"
    ))
    .expect("丛林远景");
    let soil = image::load_from_memory(include_bytes!(
        "../../../assets/storybook/collection/cliff.jpg"
    ))
    .expect("草土地形");
    let roster = ["player", "soldier", "sniper", "jumper"]
        .map(|name| painted_sprite("contra", name).unwrap());
    for (scale, zoom, name) in [
        (X8, 1, "contra_scene"),
        (REAL_SCALE, REAL_ZOOM, "contra_scene_real"),
    ] {
        let w = (180.0 * scale).round() as u32;
        let h = (54.0 * scale).round() as u32;
        let ground = (42.0 * scale).round() as i64;
        let mut scene = background
            .resize_to_fill(w, h, FilterType::Triangle)
            .into_rgba8();
        imageops::overlay(
            &mut scene,
            &soil
                .resize_exact(w, h - ground as u32, FilterType::Triangle)
                .into_rgba8(),
            0,
            ground,
        );
        for (i, (image, size)) in roster.iter().enumerate() {
            let sprite = imageops::resize(
                image,
                (size.x * scale).round() as u32,
                (size.y * scale).round() as u32,
                FilterType::Lanczos3,
            );
            let x =
                ((23.0 + 44.0 * i as f32) * scale).round() as i64 - i64::from(sprite.width()) / 2;
            imageops::overlay(&mut scene, &sprite, x, ground - i64::from(sprite.height()));
        }
        imageops::resize(&scene, w * zoom, h * zoom, FilterType::Nearest)
            .save(format!("{OUT_DIR}/{name}.png"))
            .expect("并排场景可写入");
    }
}

/// 把"我的精灵图"与参考截图并排（参考图等比缩到等高），便于校准配色/姿势。
fn compare(mine_path: &str, ref_path: &str, out_path: &str) {
    let mine = image::open(mine_path)
        .unwrap_or_else(|e| panic!("打不开 {mine_path}: {e}"))
        .to_rgba8();
    let reference = image::open(ref_path)
        .unwrap_or_else(|e| panic!("打不开 {ref_path}: {e}"))
        .to_rgba8();
    let h = mine.height().max(reference.height());
    let scale_to_h = |img: &image::RgbaImage| -> image::RgbaImage {
        if img.height() == h {
            img.clone()
        } else {
            let nw = (img.width() as f32 * h as f32 / img.height() as f32).round() as u32;
            image::imageops::resize(img, nw.max(1), h, image::imageops::FilterType::Nearest)
        }
    };
    let a = scale_to_h(&mine);
    let b = scale_to_h(&reference);
    let gap = 8u32;
    let out_w = a.width() + gap + b.width();
    let mut out = image::RgbaImage::from_pixel(out_w, h, image::Rgba([24, 24, 28, 255]));
    image::imageops::overlay(&mut out, &a, 0, 0);
    image::imageops::overlay(&mut out, &b, (a.width() + gap) as i64, 0);
    out.save(out_path)
        .unwrap_or_else(|e| panic!("写 {out_path} 失败: {e}"));
    println!("✓ 并排图 {out_path}（左=我的 {}px，右=参考 {}px）", a.width(), b.width());
}
