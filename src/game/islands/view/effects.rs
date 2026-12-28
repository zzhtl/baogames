//! 所有演出都由固定步的状态驱动，暂停时动作和粒子一起冻结。
use super::{CREAM, Draw, Light};
use bevy::prelude::*;

impl Draw<'_> {
    pub(super) fn glow(&mut self, at: Vec2, diameter: f32, color: Color, z: f32) {
        (self.sprite)(
            self.art
                .collection
                .light(Light::Glow, Vec2::splat(diameter), color),
            at,
            z,
            0.,
        );
    }

    pub(super) fn line(&mut self, a: Vec2, b: Vec2, width: f32, color: Color, z: f32) {
        let delta = b - a;
        let size = Vec2::new(delta.length(), width);
        (self.sprite)(
            self.art.collection.light(Light::Glow, size, color),
            (a + b) * 0.5,
            z,
            delta.to_angle(),
        );
    }

    pub(super) fn ring(&mut self, at: Vec2, radius: f32, color: Color, z: f32) {
        (self.sprite)(
            self.art
                .collection
                .light(Light::Ring, Vec2::splat(radius * 2.5), color),
            at,
            z,
            0.,
        );
    }

    pub(super) fn spark(&mut self, at: Vec2, size: f32, color: Color) {
        (self.sprite)(
            self.art
                .collection
                .light(Light::Spark, Vec2::splat(size), color),
            at,
            7.,
            self.t * 2.,
        );
    }

    pub(super) fn slash(&mut self, at: Vec2, radius: f32, angle: f32, color: Color) {
        for (i, (scale, tint)) in [
            (1., color),
            (0.95, Color::WHITE),
            (0.76, color.with_alpha(0.65)),
        ]
        .into_iter()
        .enumerate()
        {
            let arc =
                self.art
                    .collection
                    .light(Light::Arc, Vec2::splat(radius * scale * 2.5), tint);
            (self.sprite)(arc, at, 6. + 0.1 * i as f32, angle - i as f32 * 0.24);
        }
        self.spark(at + Vec2::from_angle(angle) * radius, radius * 0.8, CREAM);
    }

    // progress 从 0 到 1，冲击波先快后慢，碎片各自沿不同方向飞散。
    pub(super) fn burst(&mut self, at: Vec2, radius: f32, progress: f32, color: Color) {
        let fade = 1. - progress;
        let r = radius * (1. - 0.84 * fade * fade);
        self.glow(at, radius * 2.6, color.with_alpha(fade * 0.75), 1.5);
        self.ring(at, r, color.with_alpha(fade), 6.);
        self.spark(at, radius * fade, Color::WHITE);
        for i in 0..10 {
            let dir = Vec2::from_angle(i as f32 * 2.4);
            let p = at + dir * r * (0.74 + (i % 4) as f32 * 0.17);
            if i % 3 == 0 {
                self.spark(p, radius * 0.48 * fade, CREAM);
            } else {
                self.line(p - dir * radius * 0.64, p, 12. * fade, color, 6.1);
            }
        }
    }

    pub(super) fn jet(&mut self, at: Vec2, direction: Vec2, length: f32, color: Color) {
        let back = at - direction * length * (1. + 0.12 * (self.t * 42.).sin());
        for (w, tint) in [(64., color), (16., Color::WHITE)] {
            self.line(back, at + direction * length * 0.26, w, tint, 1.8);
        }
        for i in 0..6 {
            let p = (self.t * 2.6 + i as f32 * 0.17).fract();
            let side = (i as f32 * 4.3).sin() * (6. + p * 14.);
            self.spark(
                at.lerp(back, p) + direction.perp() * side,
                19. * (1. - p),
                color,
            );
        }
    }
}
