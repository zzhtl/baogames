//! 同一套等轴积木用于封面和搭建台。纹理在启动时绘制一次。
use super::texture;
use bevy::prelude::*;
use image::{Rgba, RgbaImage, imageops::overlay};

#[derive(Clone)]
pub(in crate::game) struct BlockArt {
    pub floor: Handle<Image>,
    pub cubes: [Handle<Image>; 4],
    pub cover: Handle<Image>,
}

fn block(rgb: [u8; 3], thickness: f32) -> RgbaImage {
    // 上表面是宽高比 2:1 的菱形，左右面沿竖棱向下延伸。
    RgbaImage::from_fn(160, 160, |x, y| {
        let dx = x as f32 - 79.5;
        let u = dx.abs();
        let v = y as f32 + 0.5;
        let seam = 80. - u * 0.5;
        let outside = (80. - u).min(v - u * 0.5).min(seam + thickness - v);
        if outside <= 0. {
            return Rgba([0; 4]);
        }
        let top = v < seam;
        let edge = if top {
            outside.min(seam - v)
        } else {
            outside.min(v - seam).min(u)
        };
        let grain = (0.43 * (if top { v } else { v - seam }) + (u * 0.09).sin()).sin();
        let shade = if top {
            1.0
        } else if dx < 0. {
            0.88
        } else {
            0.70
        };
        let light = if top { 0.28 - v * 0.002 } else { 0.0 };
        let bevel = if edge < 2. {
            -38.
        } else if edge < 5. {
            24.
        } else {
            0.
        };
        let [r, g, b] = rgb.map(|c| {
            let base = c as f32 * shade;
            (base + (255. - base) * light + grain * 3. + bevel) as u8
        });
        Rgba([r, g, b, (outside.min(1.) * 255.) as u8])
    })
}

impl BlockArt {
    pub(super) fn new(world: &mut World) -> Self {
        let colors = [
            [28, 180, 168],
            [255, 176, 40],
            [246, 91, 77],
            [122, 103, 230],
        ];
        let cubes = colors.map(|c| block(c, 80.));
        let mut cover = RgbaImage::new(320, 320);
        for (layer, x, y) in [
            (2, 0, 120),
            (3, 160, 120),
            (0, 80, 160),
            (1, 80, 80),
            (2, 80, 0),
        ] {
            overlay(&mut cover, &cubes[layer], x, y);
        }
        Self {
            floor: texture(world, block([239, 206, 150], 16.).into()),
            cubes: cubes.map(|c| texture(world, c.into())),
            cover: texture(world, cover.into()),
        }
    }
}
