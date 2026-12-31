//! 合集奇遇在胜利或完成棋课时抽取，奖励与本局判分分开。
use super::board::BoardStage;
use super::hud::hud_text;
use super::model::{GameCategory, GameEntity, GameSession, SaveData};
use super::storybook::{CREAM, HONEY, INK, StoryArt};
use crate::common::pixel_canvas::InGameCamera;
use crate::common::render::UiFont;
use bevy::prelude::*;
use rand::{Rng, seq::IteratorRandom};
use serde::{Deserialize, Serialize};

pub(super) const STAMPS: [(usize, &str); 16] = [
    (0, "莓果野餐"),
    (3, "蝶舞花谷"),
    (4, "流星许愿"),
    (5, "松林密藏"),
    (6, "蘑菇精灵"),
    (7, "贝壳来信"),
    (8, "小龟引路"),
    (9, "月兔夜游"),
    (10, "葡萄丰收"),
    (11, "锦鲤跃门"),
    (12, "日出金山"),
    (13, "云端漫步"),
    (15, "初雪奇迹"),
    (16, "风车巡游"),
    (20, "远航归来"),
    (22, "万家灯火"),
];

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Album {
    pub counts: [u16; 16],
    misses: u8,
}

impl Album {
    pub fn collected(&self) -> usize {
        self.counts.iter().filter(|&&n| n > 0).count()
    }

    fn draw(&mut self, rng: &mut impl Rng) -> Option<usize> {
        if self.collected() > 0 && self.misses < 2 && !rng.gen_bool(0.4) {
            self.misses += 1;
            return None;
        }
        self.misses = 0;
        let least = self.counts.iter().min()?;
        let index = (0..STAMPS.len())
            .filter(|&i| self.counts[i] == *least)
            .choose(rng)?;
        self.counts[index] = self.counts[index].saturating_add(1);
        Some(index)
    }
}

#[derive(Component)]
pub(super) struct Prize {
    age: f32,
    slot: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn trigger(
    mut commands: Commands,
    session: Res<GameSession>,
    board: Option<Res<BoardStage>>,
    mut save: ResMut<SaveData>,
    art: Res<StoryArt>,
    font: Res<UiFont>,
    camera: Single<Entity, With<InGameCamera>>,
    mut awarded: Local<bool>,
    old: Query<Entity, With<Prize>>,
) {
    let success = session.finished && session.won
        || board.as_deref().is_some_and(BoardStage::lesson_complete);
    if session.is_added() || !success {
        *awarded = false;
    }
    if !success || *awarded || session.paused {
        return;
    }
    *awarded = true;
    let pick = save.album.draw(&mut rand::thread_rng());
    save.store();
    let Some(index) = pick else { return };
    for id in &old {
        commands.entity(id).try_despawn();
    }
    let (icon, name) = STAMPS[index];
    let compact = session.kind.category() == GameCategory::Board;
    let (x, y, w) = if compact {
        (14., 232., 174.)
    } else {
        (0., 202., 330.)
    };
    let root = commands
        .spawn((
            art.rounded(Vec2::new(w, if compact { 36. } else { 44. }), INK),
            Transform::from_xyz(x, y, 72.),
            Visibility::Inherited,
            ChildOf(*camera),
            GameEntity,
            Prize { age: 0., slot: 0 },
        ))
        .id();
    commands.spawn((
        art.collection.token(icon, if compact { 30. } else { 39. }),
        Transform::from_xyz(-w * 0.5 + 25., 0., 1.),
        ChildOf(root),
    ));
    let title = if compact {
        format!("奇遇 · {name}")
    } else {
        format!("奇遇 · {name}   图鉴 {}/16", save.album.collected())
    };
    hud_text(
        &mut commands,
        &font,
        root,
        &title,
        Vec2::X * 19.,
        if compact { 15. } else { 18. },
        HONEY,
        (),
    );
    if !compact {
        for i in 1..=16 {
            commands.spawn((
                art.collection.token(if i % 3 == 0 { icon } else { 4 }, 21.),
                Transform::default(),
                ChildOf(root),
                Prize { age: 0., slot: i },
            ));
        }
    }
}

pub(super) fn animate(
    time: Res<Time>,
    mut commands: Commands,
    mut prizes: Query<(Entity, &mut Prize, &mut Transform, &mut Sprite)>,
) {
    for (id, mut p, mut t, mut sprite) in &mut prizes {
        p.age += time.delta_secs();
        if p.slot == 0 {
            t.scale = Vec3::splat(1. + (1. - p.age * 4.).max(0.) * 0.14);
            if p.age >= 3.6 {
                commands.entity(id).try_despawn();
            }
        } else {
            let n = p.slot as f32;
            let a = (p.age / 1.5).min(1.);
            let side = if p.slot % 2 == 0 { 1. } else { -1. };
            t.translation = Vec3::new(
                side * (155. + a * (75. + n * 6.)),
                (n * 7.).sin() * 30. + a * 50. - a * a * 241.,
                2.,
            );
            t.rotation = Quat::from_rotation_z(n + a * 4.);
            sprite.color = CREAM.with_alpha(1. - a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn first_win_and_every_third_win_guarantee_a_stamp_and_sets_fill_without_duplicates() {
        let mut rng = StdRng::seed_from_u64(111);
        let mut album = Album::default();
        assert!(album.draw(&mut rng).is_some());
        let mut misses = 0;
        let mut total = 1;
        for _ in 0..120 {
            if album.draw(&mut rng).is_some() {
                total += 1;
            } else {
                misses += 1;
            }
            assert!(album.misses <= 2);
            assert_eq!(album.collected(), total.min(16));
            assert!(album.counts.iter().all(|&n| n as usize >= total / 16));
        }
        assert!(misses > 0);
    }
}
