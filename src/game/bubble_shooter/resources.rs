use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::common::input::ActionState;
use crate::common::settings::{InputAction, PlayerSlot};

#[derive(Resource, Default)]
pub struct BubbleControls {
    aim_axis: f32,
    pub mouse_aim: Option<f32>,
    fire_buffer_ticks: u8,
    pub swap: bool,
}

impl BubbleControls {
    pub fn sample(&mut self, actions: &ActionState) {
        self.swap |= actions.just_pressed(PlayerSlot::One, InputAction::Secondary);
        self.aim_axis = actions.movement(PlayerSlot::One).x;
        if actions.just_pressed(PlayerSlot::One, InputAction::Primary) {
            self.fire_buffer_ticks = 8;
        }
    }

    pub fn aim_at(&mut self, pos: Vec2, shoot: bool) {
        use super::constants::{CANNON_X, CANNON_Y};
        self.mouse_aim = Some((pos.x - CANNON_X).atan2(pos.y - CANNON_Y));
        if shoot {
            self.fire_buffer_ticks = 8;
        }
    }

    pub fn aim_axis(&self) -> f32 {
        self.aim_axis
    }

    pub fn take_fire(&mut self, ready: bool) -> bool {
        if self.fire_buffer_ticks == 0 {
            return false;
        }
        if ready {
            self.fire_buffer_ticks = 0;
            true
        } else {
            self.fire_buffer_ticks -= 1;
            false
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[derive(Resource)]
pub struct BubbleStage {
    pub grid: Vec<Vec<Option<u8>>>,
    pub descend: usize,
    pub aim: f32,
    pub current: u8,
    pub next: u8,
    pub shot_active: bool,
    pub shots_left_for_descend: i32,
    pub max_shots_per_descend: i32,
    #[allow(dead_code)]
    pub colors_count: u8,
    pub message: String,
    pub message_clock: f32,
    pub flash_clock: f32,
    pub recoil_clock: f32,
    pub combo_streak: u8,
}

/// 圆形泡泡的预绘制贴图：球体、六种轮廓印记和高光。颜色通过 `Sprite.color` 染色。
#[derive(Resource, Clone)]
pub struct BubbleAssets {
    pub stamped: [Handle<Image>; 6],
    pub highlight: Handle<Image>,
}

impl FromWorld for BubbleAssets {
    fn from_world(world: &mut World) -> Self {
        let highlight = build_highlight_image();
        let mut images = world.resource_mut::<Assets<Image>>();
        BubbleAssets {
            stamped: std::array::from_fn(|i| images.add(build_ball_image(i))),
            highlight: images.add(highlight),
        }
    }
}

fn build_ball_image(stamp: usize) -> Image {
    // 64x64 的圆球，渐变明暗模拟立体感。Alpha 在边缘抗锯齿。
    const SIZE: u32 = 64;
    let r = SIZE as f32 / 2.0;
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            let dist = (dx * dx + dy * dy).sqrt();
            let i = ((y * SIZE + x) * 4) as usize;
            let edge_outer = r - 0.5;
            let edge_inner = r - 2.0;
            let alpha = if dist <= edge_inner {
                1.0
            } else if dist <= edge_outer {
                ((edge_outer - dist) / (edge_outer - edge_inner)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            // 立体着色：左上偏亮，右下偏暗（球面 Lambert 简化）
            let nx = dx / r;
            let ny = dy / r;
            let z2 = (1.0 - nx * nx - ny * ny).max(0.0);
            let z = z2.sqrt();
            let light = (-0.45 * nx - 0.45 * ny + 0.75 * z).clamp(0.0, 1.0);
            let value = (0.55 + 0.45 * light).clamp(0.0, 1.0);
            let v8 = (value * 255.0) as u8;
            // 色号和印记一一对应；发射、下一颗和棋盘上的同色泡泡使用同一纹理。
            let mark = match stamp {
                0 => (dx.abs() + dy.abs()) < 8.0,
                1 => (4.0..8.0).contains(&dist),
                2 => (-8.0..6.0).contains(&dy) && dx.abs() < (dy + 8.0) * 0.55,
                3 => dx.abs() < 6.0 && dy.abs() < 6.0,
                4 => (dx.abs() < 2.8 && dy.abs() < 8.0) || (dy.abs() < 2.8 && dx.abs() < 8.0),
                5 => dx.abs() < 8.5 && dy.abs() < 3.0,
                _ => false,
            };
            let v8 = if mark { v8 / 2 } else { v8 };
            data[i] = v8;
            data[i + 1] = v8;
            data[i + 2] = v8;
            data[i + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn build_highlight_image() -> Image {
    // 32x32 的柔和白色高光圆点（径向衰减），叠加在球的左上方。
    const SIZE: u32 = 32;
    let r = SIZE as f32 / 2.0;
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            let d = (dx * dx + dy * dy).sqrt() / r;
            let i = ((y * SIZE + x) * 4) as usize;
            let alpha = (1.0 - d.clamp(0.0, 1.0)).powf(2.2);
            data[i] = 255;
            data[i + 1] = 255;
            data[i + 2] = 255;
            data[i + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::BubbleControls;

    #[test]
    fn fire_buffer_waits_for_cannon_and_fires_once() {
        let mut controls = BubbleControls {
            fire_buffer_ticks: 2,
            ..Default::default()
        };
        assert!(!controls.take_fire(false));
        assert!(controls.take_fire(true));
        assert!(!controls.take_fire(true));
    }
}

#[cfg(test)]
mod stamp_tests {
    use super::build_ball_image;
    use std::collections::HashSet;

    #[test]
    fn all_six_colors_keep_a_distinct_mark_in_grayscale() {
        let mut stamps = HashSet::new();
        for kind in 0..6 {
            let bytes = build_ball_image(kind).data.unwrap();
            assert!(
                stamps.insert(
                    bytes
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|px| px[0])
                        .collect::<Vec<_>>()
                )
            );
        }
    }
}
