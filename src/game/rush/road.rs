//! 以玩家脚下为深度零点。路面、沿途物体和鼠标选道都用同一个透视投影。
use super::{Course, Runner};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};

const HORIZON: f32 = 112.;
pub(super) const PLAYER_Y: f32 = -164.;
pub(super) const HALF_WIDTH: f32 = 248.;
pub(super) const LANE: f32 = 2. / 3.;

pub(super) struct Road {
    pub distance: f32,
    pub focal: f32,
    bend: f32,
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

impl Road {
    fn run(run: &Runner) -> Self {
        Self {
            distance: run.distance,
            focal: 12.,
            bend: 95. * (run.distance / 28.).sin(),
        }
    }

    pub fn new(course: &Course) -> Self {
        match course {
            Course::Run(run) => Self::run(run),
            Course::Race(k) => Self {
                distance: k.distance,
                focal: 21.,
                bend: 212. * k.turn(k.distance + 15.),
            },
        }
    }

    fn at_scale(&self, scale: f32) -> Slice {
        Slice {
            scale,
            y: HORIZON - (HORIZON - PLAYER_Y) * scale,
            center: self.bend * (1. - scale).powi(2),
        }
    }

    pub fn at(&self, d: f32) -> Slice {
        self.at_scale(self.focal / (self.focal + d))
    }

    pub fn far(&self) -> f32 {
        self.focal * 9.
    }

    pub fn clicked_lane(run: &Runner, pos: Vec2) -> i8 {
        let scale = ((HORIZON - pos.y) / (HORIZON - PLAYER_Y)).clamp(0.16, 1.4);
        let slice = Self::run(run).at_scale(scale);
        ((pos.x - slice.center) / (scale * HALF_WIDTH * LANE))
            .round()
            .clamp(-1., 1.) as i8
    }

    // 木板、路肩与车道线合到一张网格，按绝对里程对齐，经过摄像机时平滑移出画面。
    pub fn mesh(&self, course: &Course) -> Mesh {
        let mut surface = Surface::default();
        let runner = matches!(course, Course::Run(_));
        let step = if runner { 1.45 } else { 3.0 };
        let first = ((self.distance - self.focal * 0.32) / step).floor() as i32;
        let last = ((self.distance + self.far()) / step).ceil() as i32;
        for i in first..last {
            let d = i as f32 * step - self.distance;
            let a = self.at(d);
            let b = self.at(d + step);
            let odd = i.rem_euclid(2) == 1;
            let grass = match (runner, i.rem_euclid(4) < 2) {
                (true, true) => 0x7fba67,
                (true, false) => 0x8ac66d,
                (false, true) => 0x65b692,
                (false, false) => 0x72bf94,
            };
            surface.band(a, b, -35., 35., grass);
            if runner {
                let wood = [0xd7975d, 0xe1a66b, 0xdda064, 0xe7ae74][i.rem_euclid(4) as usize];
                surface.band(a, b, -1., 1., wood);
                surface.band(a, self.at(d + 0.085), -1., 1., 0x99563a);
                surface.band(self.at(d + 0.085), self.at(d + 0.17), -1., 1., 0xf3c88c);
            } else {
                surface.band(a, b, -1., 1., if odd { 0x575b71 } else { 0x54576c });
            }
            for side in [-1., 1.] {
                if runner {
                    surface.band(a, b, side - 0.044, side + 0.044, 0x884729);
                    surface.band(a, b, side - 0.027, side + 0.027, 0xf4ba64);
                    let x = side / 3.;
                    surface.band(a, b, x - 0.008, x + 0.008, 0xb06b45);
                } else {
                    surface.band(
                        a,
                        b,
                        side - 0.06,
                        side + 0.06,
                        if odd { 0xfd624b } else { 0xfff6dc },
                    );
                    let edge = side * 0.91;
                    surface.band(a, b, edge - 0.012, edge + 0.012, 0xffdf7b);
                    let x = side / 3.;
                    if odd {
                        surface.band(a, b, x - 0.014, x + 0.014, 0xfdf5de);
                    }
                }
            }
        }
        let line = match course {
            Course::Run(run) => run.finish,
            Course::Race(k) => {
                for (at, x) in k.pads() {
                    let d = at - self.distance;
                    if !(-2.5..self.far()).contains(&d) {
                        continue;
                    }
                    let w = super::kart::PAD_HALF;
                    surface.band(self.at(d - 3.), self.at(d + 3.), x - w, x + w, 0xffdf64);
                    surface.band(
                        self.at(d - 2.7),
                        self.at(d + 2.7),
                        x - w + 0.03,
                        x + w - 0.03,
                        0x01a7c6,
                    );
                    for row in [-1.6, 0.45] {
                        let p = self.at(d + row);
                        let q = self.at(d + row + 0.95);
                        let r = self.at(d + row + 0.5);
                        let s = self.at(d + row + 1.45);
                        for side in [-1., 1.] {
                            let outer = x + 0.18 * side;
                            surface.quad([(p, outer), (q, x), (s, x), (r, outer)], 0xfffbd8);
                        }
                    }
                }
                k.lap_length() * k.lap() as f32
            }
        } - self.distance;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicking_curved_lanes_matches_their_projected_positions() {
        let mut runner = Runner::new(1);
        runner.distance = 42.;
        let road = Road::run(&runner);
        for d in [0., 12., 36., 54.] {
            let slice = road.at(d);
            for lane in -1..=1 {
                let pos = Vec2::new(slice.x(lane as f32 * LANE), slice.y);
                assert_eq!(Road::clicked_lane(&runner, pos), lane);
            }
        }
    }
}
