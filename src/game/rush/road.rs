//! 以玩家脚下为深度零点。路面、跳台和沿途物体都用同一个透视投影。
use super::Rally;
use super::track::{Object, Track};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};

const HORIZON: f32 = 112.;
pub(super) const PLAYER_Y: f32 = -164.;
pub(super) const HALF_WIDTH: f32 = 248.;

pub(super) struct Road<'a> {
    pub distance: f32,
    pub focal: f32,
    track: &'a Track,
}

#[derive(Clone, Copy)]
pub(super) struct Slice {
    pub scale: f32,
    pub y: f32,
    center: f32,
}

impl Slice {
    pub fn x(self, offset: f32) -> f32 {
        self.center + self.scale * HALF_WIDTH * offset
    }
}

impl<'a> Road<'a> {
    pub fn new(race: &'a Rally) -> Self {
        Self {
            distance: race.distance,
            focal: 21.,
            track: &race.track,
        }
    }

    pub fn at(&self, d: f32) -> Slice {
        let scale = self.focal / (self.focal + d);
        let near = self.track.profile(self.distance + d * 0.3).0;
        let mid = self.track.profile(self.distance + d * 0.6).0;
        let far = self.track.profile(self.distance + d).0;
        Slice {
            scale,
            y: HORIZON - (HORIZON - PLAYER_Y) * scale,
            center: (112. * near + 68. * mid + 32. * far) * (1. - scale).powi(2),
        }
    }
    pub fn far(&self) -> f32 {
        self.focal * 9.
    }

    pub fn mesh(&self) -> Mesh {
        let mut surface = Surface::default();
        let track = self.track;
        let step = 3.;
        let first = ((self.distance - self.focal * 0.32) / step).floor() as i32;
        let last = ((self.distance + self.far()) / step).ceil() as i32;
        for i in first..last {
            let d = i as f32 * step - self.distance;
            let a = self.at(d);
            let b = self.at(d + step);
            let odd = i.rem_euclid(2) == 1;
            surface.band(a, b, -1.09, 1.09, 0x24385b);
            surface.band(a, b, -1., 1., if odd { 0x455c7a } else { 0x405574 });

            let split = track.profile(self.distance + d).1;
            let next = track.profile(self.distance + d + step).1;
            if split != 0. || next != 0. {
                let side = (split + next).signum();
                surface.quad(
                    [(a, split), (a, side), (b, side), (b, next)],
                    if odd { 0x099c9c } else { 0x0eb5aa },
                );
                surface.quad(
                    [(a, -split), (a, split), (b, next), (b, -next)],
                    if odd { 0xff9b37 } else { 0x26304b },
                );
            }
            for side in [-1., 1.] {
                let curb = if odd { 0x28d5fb } else { 0xfef6cf };
                surface.band(a, b, side - 0.043, side + 0.043, curb);
                let edge = side * 0.91;
                surface.band(a, b, edge - 0.009, edge + 0.009, 0xffdf7b);
                if odd {
                    let x = side / 3.;
                    surface.band(a, b, x - 0.010, x + 0.010, 0xe1edfa);
                }
            }
        }
        for mark in &track.marks {
            if mark.object != Object::Ramp {
                continue;
            }
            let d = mark.at - self.distance;
            if !(-2.5..self.far()).contains(&d) {
                continue;
            }
            let x = mark.x;
            let w = mark.half_width();
            surface.band(self.at(d - 3.), self.at(d + 3.), x - w, x + w, 0xffdf64);
            surface.band(
                self.at(d - 2.7),
                self.at(d + 2.7),
                x - w + 0.03,
                x + w - 0.03,
                0xff6919,
            );
            for row in [-1.6, 0.45] {
                let p = self.at(d + row);
                let q = self.at(d + row + 0.95);
                let r = self.at(d + row + 0.5);
                let s = self.at(d + row + 1.45);
                for side in [-1., 1.] {
                    let outer = x + 0.32 * side;
                    surface.quad([(p, outer), (q, x), (s, x), (r, outer)], 0xfffbd8);
                }
            }
        }
        let line = track.length - self.distance;
        if line < self.far() {
            for row in 0..3 {
                let a = self.at(line + row as f32 * 0.7);
                let b = self.at(line + (row + 1) as f32 * 0.7);
                for col in 0..16 {
                    let x = (col as f32 - 8.) * 0.116;
                    surface.band(
                        a,
                        b,
                        x,
                        x + 0.116,
                        if (row + col) % 2 == 0 {
                            0xfffbe9
                        } else {
                            0x252543
                        },
                    );
                }
            }
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, surface.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, surface.colors)
    }
}

#[derive(Default)]
struct Surface {
    points: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Surface {
    fn band(&mut self, a: Slice, b: Slice, left: f32, right: f32, rgb: u32) {
        self.quad([(a, left), (a, right), (b, right), (b, left)], rgb);
    }

    fn quad(&mut self, corners: [(Slice, f32); 4], rgb: u32) {
        let [_, r, g, b] = rgb.to_be_bytes();
        let color = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        for i in [0, 1, 2, 0, 2, 3] {
            let (slice, x) = corners[i];
            self.points.push([slice.x(x), slice.y, 0.]);
            self.colors.push(color);
        }
    }
}
