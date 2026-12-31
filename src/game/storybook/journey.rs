use super::{StoryArt, embedded};
use bevy::prelude::*;

#[derive(Clone)]
pub(in crate::game) struct JourneyArt {
    actors: Handle<Image>,
    lords: Handle<Image>,
    ledges: Handle<Image>,
    items: Handle<Image>,
    scenes: [Handle<Image>; 6],
}

impl JourneyArt {
    pub(super) fn new(world: &mut World) -> Self {
        Self {
            ledges: embedded(
                world,
                include_bytes!("../../../assets/storybook/journey/ledges.png"),
            ),
            lords: embedded(
                world,
                include_bytes!("../../../assets/storybook/journey/lords.png"),
            ),
            actors: embedded(
                world,
                include_bytes!("../../../assets/storybook/journey/actors.png"),
            ),
            items: embedded(
                world,
                include_bytes!("../../../assets/storybook/journey/items.png"),
            ),
            scenes: [
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes.jpg"),
                ),
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes2.jpg"),
                ),
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes3.jpg"),
                ),
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes4.jpg"),
                ),
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes5.jpg"),
                ),
                embedded(
                    world,
                    include_bytes!("../../../assets/storybook/journey/scenes6.jpg"),
                ),
            ],
        }
    }

    // 每张图集对应六章中相同序号的关卡，裁去拼接线。
    pub fn vista(&self, level: u8, size: Vec2) -> Sprite {
        let world = (level - 1) / 6;
        let center = Vec2::new(
            384. + 768. * f32::from(world % 2),
            (f32::from(world / 2) + 0.5) * 1024. / 3.,
        );
        let scale = (758. / size.x).min(331. / size.y);
        Sprite {
            rect: Some(Rect::from_center_size(center, size * scale)),
            ..StoryArt::picture(&self.scenes[(level as usize - 1) % 6], size)
        }
    }

    pub fn ledge(&self, world: usize, i: i32, w: f32) -> Sprite {
        let x = i.rem_euclid(5) as f32 * 250.;
        let y = world as f32 * 209. + 3.;
        let slice = 250. * (w / 183.).min(1.);
        Sprite {
            rect: Some(Rect::new(x, y, x + slice, y + 202.)),
            ..StoryArt::picture(&self.ledges, Vec2::new(w, 153.))
        }
    }

    pub fn lord(&self, world: usize, height: f32) -> Sprite {
        let (l, t, r, b) = [
            (0, 8, 509, 480),
            (512, 0, 1017, 481),
            (1029, 0, 1536, 479),
            (0, 495, 496, 991),
            (497, 493, 1006, 988),
            (1007, 491, 1536, 993),
        ][world];
        Sprite {
            rect: Some(Rect::new(l as f32, t as f32, r as f32, b as f32)),
            ..StoryArt::picture(
                &self.lords,
                Vec2::new(height * (r - l) as f32 / (b - t) as f32, height),
            )
        }
    }

    pub fn actor(&self, i: usize, height: f32) -> Sprite {
        let (l, t, r, b) = [
            (5, 14, 301, 351),
            (350, 28, 675, 338),
            (709, 3, 1041, 274),
            (1043, 83, 1445, 342),
            (17, 364, 336, 676),
            (335, 366, 711, 639),
            (709, 367, 1067, 667),
            (1078, 355, 1444, 684),
            (0, 691, 353, 1059),
            (354, 690, 698, 1061),
            (698, 714, 1043, 1061),
            (1051, 686, 1448, 1066),
        ][i];
        let size = Vec2::new(height * (r - l) as f32 / (b - t) as f32, height);
        Sprite {
            rect: Some(Rect::new(l as f32, t as f32, r as f32, b as f32)),
            ..StoryArt::picture(&self.actors, size)
        }
    }

    pub fn item(&self, i: usize, size: f32) -> Sprite {
        let cell = Vec2::new((i % 4) as f32, (i / 4) as f32) * 313.5;
        Sprite {
            rect: Some(Rect::from_corners(
                cell + Vec2::splat(2.),
                cell + Vec2::splat(311.),
            )),
            ..StoryArt::picture(&self.items, Vec2::splat(size))
        }
    }
}
