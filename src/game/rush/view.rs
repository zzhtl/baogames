use super::road::{HALF_WIDTH, LANE, PLAYER_Y, Road};
use super::runner::{FLIGHT, Gift, Obstacle, Runner};
use super::track::{Item, LAPS, Object, PAD_HALF};
use super::{Course, RushStage};
use crate::common::render::{UiFont, set_text};
use crate::common::settings::{InputAction, PlayerBindings};
use crate::game::hud::hud_text;
use crate::game::model::{GameEntity, GameKind, GameSession};
use crate::game::pointer::button;
use crate::game::storybook::{CREAM, HONEY, INK, PINE, StoryArt, TileArt};
use bevy::prelude::*;

#[derive(Component)]
pub(in crate::game) struct Billboard;
#[derive(Component)]
pub(in crate::game) enum Panel {
    Start,
    Pocket,
    Effect,
}
#[derive(Component)]
pub(in crate::game) struct RoadMesh;
#[derive(Component)]
pub(in crate::game) enum Readout {
    Progress,
    Stats,
    Hint,
    Pocket(&'static str),
    Effect,
}

impl Gift {
    fn label(self) -> (usize, &'static str) {
        match self {
            Self::Windmill => (16, "风车吸星"),
            Self::Butterfly => (3, "蝴蝶飞行"),
            Self::Berry => (0, "草莓补体力"),
        }
    }
}

impl Item {
    fn label(self) -> (usize, &'static str) {
        match self {
            Self::Frost => (15, "雪花减速对手"),
            Self::Umbrella => (21, "雨伞保护赛车"),
            Self::Flame => (17, "火焰冲刺"),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::game) fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    root: Entity,
    kind: GameKind,
    level: u8,
    bindings: &PlayerBindings,
    width: f32,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
) {
    let runner = kind == GameKind::Runner;
    let stage = RushStage::new(kind, level);
    let (title, horizon, gifts) = match &stage.course {
        Course::Run(_) => (
            kind.short_title(),
            1,
            [Gift::Windmill, Gift::Butterfly, Gift::Berry].map(Gift::label),
        ),
        Course::Race(k) => (
            k.track.name,
            k.track.horizon,
            [Item::Frost, Item::Umbrella, Item::Flame].map(Item::label),
        ),
    };
    commands.spawn((
        art.collection.horizon(horizon, Vec2::new(width, 290.)),
        Transform::from_xyz(0., 150., -9.),
        GameEntity,
    ));
    commands.spawn((
        Mesh2d(meshes.add(Road::new(&stage.course).mesh(&stage.course))),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0., 0., -5.),
        RoadMesh,
        GameEntity,
    ));
    // 复用视野中的树木、角色、投影和拾取物，避免每帧创建实体。
    for _ in 0..160 {
        commands.spawn((Sprite::default(), Visibility::Hidden, Billboard, GameEntity));
    }
    for (label, x, y, width, color, ink) in [
        (Readout::Progress, -218., 241., 246., CREAM, INK),
        (Readout::Stats, 48., 241., 266., CREAM, INK),
        (Readout::Hint, -89., -237., 504., PINE, CREAM),
    ] {
        let panel = commands
            .spawn((
                art.rounded(Vec2::new(width, 37.), color),
                Transform::from_xyz(x, y, 0.),
                ChildOf(root),
            ))
            .id();
        hud_text(commands, font, panel, "", Vec2::ZERO, 17., ink, label);
    }
    let key = |action| bindings.binding(action).keyboard.label();
    let primary = key(InputAction::Primary);
    let secondary = key(InputAction::Secondary);
    let up = key(InputAction::Up);
    let (first, second, action, instructions) = if runner {
        (
            "跳跃",
            "滑行",
            InputAction::Primary,
            format!("左右换道     {primary} 跳跃     {secondary} 滑行     道具自动生效"),
        )
    } else {
        (
            "道具",
            "加速",
            InputAction::Up,
            format!("左右转向    按住 {primary} 漂移    {secondary} 加速    {up} 用道具"),
        )
    };
    for (x, text, action) in [
        (212., first, action),
        (301., second, InputAction::Secondary),
    ] {
        button(
            commands,
            art,
            font,
            root,
            Vec2::new(x, -237.),
            80.,
            text,
            action,
        );
    }
    for (x, marker, readout) in [
        (-218., Panel::Effect, Readout::Effect),
        (218., Panel::Pocket, Readout::Pocket(up)),
    ] {
        let panel = commands
            .spawn((
                art.rounded(Vec2::new(246., 34.), PINE),
                Transform::from_xyz(x, 194., 0.),
                ChildOf(root),
                Visibility::Hidden,
                marker,
            ))
            .id();
        hud_text(commands, font, panel, "", Vec2::ZERO, 16., CREAM, readout);
    }
    let panel = commands
        .spawn((
            art.rounded(Vec2::new(526., 108.), HONEY),
            Transform::from_xyz(0., 158., 0.),
            ChildOf(root),
            Panel::Start,
        ))
        .id();
    hud_text(
        commands,
        font,
        panel,
        &format!("{title}   ·   点击或按 {primary} 出发"),
        Vec2::Y * 30.,
        22.,
        INK,
        (),
    );
    hud_text(commands, font, panel, &instructions, Vec2::Y, 17., INK, ());
    for (x, (icon, text)) in [-165., 0., 165.].into_iter().zip(gifts) {
        commands.spawn((
            art.collection.token(icon, 35.),
            Transform::from_xyz(x - 53., -30., 1.),
            ChildOf(panel),
        ));
        hud_text(
            commands,
            font,
            panel,
            text,
            Vec2::new(x + 17., -30.),
            16.,
            INK,
            (),
        );
    }
    commands.insert_resource(stage);
}

fn cue(r: &Runner) -> (&'static str, Option<f32>) {
    use std::f32::consts::{FRAC_PI_2, PI};
    if r.flash > 0. {
        return ("碰到障碍了，继续加油！", None);
    }
    let Some(row) = r.rows.last() else {
        return ("看见终点啦！", None);
    };
    let lane = (r.x.round() + 1.) as usize;
    let seconds = (row.at - r.distance) / r.speed;
    if let Some((Gift::Butterfly, left)) = r.effect
        && left > seconds
    {
        return ("飞过障碍啦！左右换道收集星星", None);
    }
    match row.lanes[lane] {
        Obstacle::Rock => {
            let left = row.guide < r.x.round() as i8;
            (
                "石头挡路，跟着星星换道",
                Some(if left { FRAC_PI_2 } else { -FRAC_PI_2 }),
            )
        }
        Obstacle::Log if seconds > 0.88 => ("前面有木头，看到向上的箭头再跳", None),
        Obstacle::Gate if seconds > 0.88 => ("前面有横杆，看到向下的箭头再滑", None),
        Obstacle::Log if r.height() > 0. => ("空中也可以左右换道", None),
        Obstacle::Gate if r.slide > 0. => ("滑过横杆，继续往前！", None),
        Obstacle::Log => ("现在跳跃！", Some(0.)),
        Obstacle::Gate => ("现在滑行！", Some(PI)),
        Obstacle::Clear => ("沿着星星跑，集满 10 颗得到护盾", None),
    }
}

fn readouts(stage: &RushStage, level: u8) -> [String; 3] {
    match &stage.course {
        Course::Run(r) => {
            let hint = if stage.ready {
                "点跑道换道，沿星星跑，每 10 颗得到一个护盾"
            } else {
                cue(r).0
            };
            [
                format!(
                    "第 {level} 关     {} / {} 米",
                    r.distance as u32, r.finish as u32
                ),
                format!(
                    "星星 {}     体力 {}{}",
                    r.stars,
                    r.lives,
                    if r.shield { "    护盾" } else { "" }
                ),
                hint.to_string(),
            ]
        }
        Course::Race(k) => {
            let bend = k.turn(k.distance + 15.);
            let hint = if stage.ready {
                format!("自动给油，目标{}。按住左键转向，右键漂移", k.target_label())
            } else if k.impact > 0. {
                "撞到石头啦，下次换道或用雨伞挡住".to_string()
            } else if k.grass() && !k.using(Item::Umbrella) {
                "驶回灰色赛道，恢复速度".to_string()
            } else if !k.using(Item::Umbrella)
                && k.track.marks.iter().any(|m| {
                    m.object == Object::Rock && m.at > k.distance && m.at - k.distance < 34.
                })
            {
                "前方有落石，找空隙穿过去！".to_string()
            } else if k.track.profile(k.distance + 18.).1 < 0.9 {
                "窄桥，靠中间走！".to_string()
            } else if bend.abs() > 1.2 {
                let dir = if bend > 0. { "右" } else { "左" };
                format!("向{dir}急转！漂移或按下键减速")
            } else if k.drifting {
                "漂移中！能量满了就能加速".to_string()
            } else if k.boost > 0. {
                "加速冲刺！注意前方弯道".to_string()
            } else if bend.abs() > 0.18 {
                let dir = if bend > 0. { "右" } else { "左" };
                format!("向{dir}转弯，按住漂移键积攒能量")
            } else {
                format!("目标{}     压过蓝色箭头可以加速", k.target_label())
            };
            [
                format!(
                    "第 {level} 关   {}/{} 圈   第 {} 名",
                    k.lap(),
                    LAPS,
                    k.rank()
                ),
                format!(
                    "{:.0} km/h      能量 {:.0}%",
                    k.speed * 3.6,
                    k.charge.floor()
                ),
                hint,
            ]
        }
    }
}

pub(in crate::game) fn hud(
    stage: Res<RushStage>,
    session: Res<GameSession>,
    mut panels: Query<(&Panel, &mut Visibility)>,
    mut labels: Query<(&Readout, &mut Text2d)>,
) {
    if !stage.is_changed() {
        return;
    }
    let (held, effect) = match &stage.course {
        Course::Run(r) => (
            None,
            r.effect.map(|(gift, time)| match gift {
                Gift::Berry => "草莓补体力  +50 分".to_owned(),
                _ => format!("{}   {time:.1} 秒", gift.label().1),
            }),
        ),
        Course::Race(k) => (
            k.held,
            k.effect.map(|(item, time)| {
                let ability = match item {
                    Item::Frost => "对手速度减半",
                    Item::Umbrella => "不怕出界和落石",
                    Item::Flame => "冲刺不甩尾",
                };
                format!("{ability}   {time:.1} 秒")
            }),
        ),
    };
    for (panel, mut visibility) in &mut panels {
        let visible = match panel {
            Panel::Start => stage.ready,
            Panel::Pocket => held.is_some(),
            Panel::Effect => effect.is_some(),
        };
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let [progress, stats, hint] = readouts(&stage, session.level);
    for (label, mut text) in &mut labels {
        let pocket;
        set_text(
            &mut text,
            match label {
                Readout::Progress => &progress,
                Readout::Stats => &stats,
                Readout::Hint => &hint,
                Readout::Pocket(key) => {
                    let Some(item) = held else { continue };
                    pocket = format!("按 {key} 使用    {}", item.label().1);
                    &pocket
                }
                Readout::Effect => effect.as_deref().unwrap_or_default(),
            },
        );
    }
}

pub(in crate::game) fn render(
    stage: Res<RushStage>,
    art: Res<StoryArt>,
    road_mesh: Single<&Mesh2d, With<RoadMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sprites: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Billboard>>,
) {
    if !stage.is_changed() {
        return;
    }
    let road = Road::new(&stage.course);
    if let Some(mesh) = meshes.get_mut(&road_mesh.0) {
        *mesh = road.mesh(&stage.course);
    }
    let mut pool = sprites.iter_mut();
    let mut draw = |sprite: Sprite, x, y, z, angle| {
        let (mut image, mut transform, mut visibility) = pool.next().expect("视野中的精灵数量超限");
        *image = sprite;
        *transform = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_z(angle));
        *visibility = Visibility::Inherited;
    };
    let atlas = &art.collection;
    let shadow = |size| atlas.form(6, size, Color::srgba(0.13, 0.06, 0.12, 0.35));
    let spacing = road.focal * 0.7;
    let first = (road.distance / spacing).floor() as i32;
    let horizon = match &stage.course {
        Course::Race(k) => k.track.horizon,
        Course::Run(_) => 1,
    };
    // 远处树木与近处路标按同一深度排序。越过脚下的树会继续向画面两侧移出。
    for i in first..=first + 13 {
        for side in [-1., 1.] {
            let d = (i as f32 + 0.2 * side) * spacing - road.distance;
            if d < -0.32 * road.focal {
                continue;
            }
            let slice = road.at(d);
            let s = slice.scale;
            let z = s * 5.;
            let variant = (i + side as i32).rem_euclid(5);
            let size = [265., 310., 222., 268., 325.][variant as usize] * s;
            let x = slice.x(side) + side * 0.62 * HALF_WIDTH * s;
            draw(
                shadow(Vec2::new(size * 0.8, size * 0.16)),
                x,
                slice.y,
                z - 0.02,
                0.,
            );
            if slice.width < 1. {
                draw(atlas.token(18, size * 0.48), x, slice.y + 10. * s, z, 0.);
            } else if horizon == 2 {
                let mut stone = art.tile(TileArt::Stone, size * 0.72);
                stone.color = Color::srgb(0.51, 0.86, 1.);
                draw(stone, x, slice.y + size * 0.28, z, 0.);
                draw(
                    atlas.token(22, size * 0.38),
                    x,
                    slice.y + size * 0.74,
                    z + 0.01,
                    0.,
                );
            } else if horizon == 4 {
                let tile = if variant == 0 {
                    TileArt::OpenGate
                } else {
                    TileArt::Brick
                };
                draw(art.tile(tile, size * 0.92), x, slice.y + size * 0.41, z, 0.);
            } else {
                let tree = if variant < 2 || horizon == 3 { 9 } else { 8 };
                draw(
                    atlas.rush(tree, Vec2::splat(size)),
                    x,
                    slice.y + size * 0.45,
                    z,
                    0.,
                );
            }
            if let Course::Race(k) = &stage.course {
                let bend = k.turn(road.distance + d);
                if bend * side < -0.25 {
                    let mut sign = atlas.rush(10, Vec2::splat(114. * s));
                    sign.flip_x = bend < 0.;
                    draw(sign, slice.x(side * 1.23), slice.y + 49. * s, z + 0.02, 0.);
                }
            } else if variant != 3 {
                draw(
                    atlas.token(if variant == 0 { 6 } else { 1 }, 53. * s),
                    slice.x(side * 1.18),
                    slice.y + 16. * s,
                    z + 0.02,
                    0.,
                );
            }
        }
    }

    // 两款游戏用同样的金边圆牌表示可以拾取的道具。
    let mut pickup = |at: f32, offset: f32, icon: usize| {
        let d = at - road.distance;
        if !(0.0..road.far()).contains(&d) {
            return;
        }
        let slice = road.at(d);
        let s = slice.scale;
        let x = slice.x(offset);
        let y = slice.y + (62. + 6. * (at + road.distance * 0.4).sin()) * s;
        draw(shadow(Vec2::new(100., 22.) * s), x, slice.y, 5. * s, 0.);
        draw(
            atlas.form(6, Vec2::splat(125. * s), HONEY),
            x,
            y,
            5. * s + 0.04,
            0.,
        );
        draw(
            atlas.form(6, Vec2::splat(106. * s), CREAM),
            x,
            y,
            5. * s + 0.05,
            0.,
        );
        draw(atlas.token(icon, 86. * s), x, y, 5. * s + 0.06, 0.);
    };
    match &stage.course {
        Course::Run(r) => {
            for &(at, lane, gift) in &r.gifts {
                pickup(at, lane as f32 * LANE, gift.label().0);
            }
            for row in r
                .rows
                .iter()
                .rev()
                .take_while(|row| row.at - r.distance <= road.far())
            {
                let slice = road.at(row.at - r.distance);
                let s = slice.scale;
                for (i, obstacle) in row.lanes.iter().enumerate() {
                    let (frame, width, height, base) = match obstacle {
                        Obstacle::Clear => continue,
                        Obstacle::Rock => (11, 150., 140., 0.4),
                        Obstacle::Log => (12, 174., 115., 0.29),
                        Obstacle::Gate => (13, 175., 223., 0.29),
                    };
                    let x = slice.x((i as f32 - 1.) * LANE);
                    draw(
                        shadow(Vec2::new(width, 32.) * s),
                        x,
                        slice.y,
                        5. * s - 0.02,
                        0.,
                    );
                    draw(
                        atlas.rush(frame, Vec2::new(width, height) * s),
                        x,
                        slice.y + height * s * base,
                        5. * s,
                        0.,
                    );
                }
            }
            for &(at, lane) in r
                .trail
                .iter()
                .rev()
                .take_while(|(at, _)| at - r.distance <= road.far())
            {
                let d = at - r.distance;
                let slice = road.at(d);
                let s = slice.scale;
                let wave = (r.distance * 0.65 + at).sin();
                let mut lane = lane as f32;
                if let Some((Gift::Windmill, time)) = r.effect
                    && d < time * r.speed
                {
                    lane = r.x + (lane - r.x) * (d / 12.).min(1.);
                }
                draw(
                    atlas.token(4, 54. * s),
                    slice.x(lane * LANE),
                    slice.y + (37. + wave * 5.) * s,
                    5. * s + 0.03,
                    wave * 0.15,
                );
            }
            let x = r.x * LANE * HALF_WIDTH;
            let mut height = r.height();
            if let Some((Gift::Butterfly, time)) = r.effect {
                let rise = (time.min(FLIGHT - time) * 4.).min(1.);
                height = height.max(rise * (1.12 + 0.05 * (time * 9.).sin()));
            }
            let sliding = r.slide > 0. && height == 0.;
            let stride = (r.distance * 1.25) as usize % 4;
            let frame = if height > 0. {
                2
            } else if sliding {
                3
            } else {
                stride % 2
            };
            let y = PLAYER_Y + height * 114. + if sliding { 35. } else { 62. };
            draw(
                shadow(Vec2::new(115., 30.) * (1. - height * 0.3)),
                x,
                PLAYER_Y,
                5.05,
                0.,
            );
            if r.shield {
                draw(
                    atlas.form(6, Vec2::splat(198.), Color::srgba(0.34, 0.98, 1., 0.55)),
                    x,
                    y,
                    5.1,
                    0.,
                );
            }
            let mut hero = atlas.rush(
                frame,
                if sliding {
                    Vec2::new(154., 85.)
                } else {
                    Vec2::splat(135.)
                },
            );
            hero.flip_x = stride >= 2 && frame < 2;
            if r.flash > 0. && ((r.flash * 12.) as u32).is_multiple_of(2) {
                hero.color = Color::srgba(1., 0.6, 0.5, 0.65);
            }
            draw(hero, x, y, 5.2, 0.);
            if let Some((gift, time)) = r.effect {
                let icon = gift.label().0;
                match gift {
                    Gift::Butterfly => {
                        for side in [-1., 1.] {
                            let flap = (time * 14.).sin();
                            draw(
                                atlas.token(icon, 73.),
                                x + side * 65.,
                                y + 25. + 9. * flap,
                                5.3,
                                side * flap * 0.4,
                            );
                        }
                    }
                    Gift::Windmill => draw(
                        atlas.token(icon, 62.),
                        x + 60.,
                        y + 18.,
                        5.3,
                        (time * 8.).sin() * 0.18,
                    ),
                    Gift::Berry => draw(atlas.token(icon, 55.), x, y + 130. - time * 32., 5.3, 0.),
                }
            }
            if !stage.ready
                && let Some(angle) = cue(r).1
            {
                draw(atlas.form(6, Vec2::splat(77.), CREAM), 0., 157., 8., 0.);
                draw(atlas.form(6, Vec2::splat(68.), PINE), 0., 157., 8.1, 0.);
                let offset = Vec2::from_angle(angle).perp() * 9.;
                draw(
                    atlas.form(5, Vec2::new(43., 25.), HONEY),
                    offset.x,
                    157. + offset.y,
                    8.2,
                    angle,
                );
                draw(
                    Sprite::from_color(HONEY, Vec2::new(13., 20.)),
                    -offset.x,
                    157. - offset.y,
                    8.3,
                    angle,
                );
            }
        }
        Course::Race(k) => {
            for mark in &k.track.marks {
                if let Object::Pickup(item) = mark.object {
                    pickup(mark.at, mark.x, item.label().0);
                }
            }
            for mark in &k.track.marks {
                let d = mark.at - k.distance;
                if mark.object != Object::Rock || !(0.0..road.far()).contains(&d) {
                    continue;
                }
                let slice = road.at(d);
                let s = slice.scale;
                let x = slice.x(mark.x);
                let w = slice.x(PAD_HALF) - slice.x(-PAD_HALF);
                draw(shadow(Vec2::new(w, 30. * s)), x, slice.y, 5. * s, 0.);
                draw(
                    atlas.rush(11, Vec2::new(w, 124. * s)),
                    x,
                    slice.y + 49. * s,
                    5. * s + 0.01,
                    0.,
                );
            }
            for (i, &at) in k.rivals.iter().enumerate() {
                let d = at - k.distance;
                if !(-6.0..=road.far()).contains(&d) {
                    continue;
                }
                let slice = road.at(d);
                let s = slice.scale;
                let x = slice.x(k.rival_x(i));
                let mut car = atlas.rush(5 + i, Vec2::splat(115. * s));
                if k.using(Item::Frost) {
                    car.color = Color::srgb(0.45, 0.85, 1.);
                    draw(
                        atlas.token(15, 63. * s),
                        x,
                        slice.y + 119. * s,
                        5. * s,
                        k.time * 2.,
                    );
                }
                car.color.set_alpha(((d + 6.) / 6.).min(1.));
                draw(
                    shadow(Vec2::new(143., 35.) * s),
                    x,
                    slice.y,
                    5. * s - 0.02,
                    0.,
                );
                draw(car, x, slice.y + 46. * s, 5. * s, -0.09 * k.turn(at));
            }
            let x = k.x * HALF_WIDTH;
            draw(shadow(Vec2::new(180., 47.)), x, PLAYER_Y, 7., 0.);
            if k.using(Item::Umbrella) {
                draw(
                    atlas.form(6, Vec2::splat(235.), Color::srgba(1., 0.89, 0.34, 0.52)),
                    x,
                    PLAYER_Y + 70.,
                    7.1,
                    0.,
                );
                draw(atlas.token(21, 74.), x + 54., PLAYER_Y + 113., 7.3, -0.18);
            }
            if k.using(Item::Flame) || k.boost > 0. || k.drifting {
                for side in [-1., 1.] {
                    let (size, offset) = if k.using(Item::Flame) {
                        (94., 27.)
                    } else if k.boost > 0. {
                        (68., 18.)
                    } else {
                        (34., 55.)
                    };
                    let exhaust = x + side * offset;
                    let mut jet = atlas.token(17, size + 7. * (k.time * 32.).sin());
                    // 尾焰只取篝火图标的火苗部分。
                    if let Some(rect) = &mut jet.rect {
                        rect.max.y -= 35.;
                    }
                    draw(jet, exhaust, PLAYER_Y - 6., 7.1, std::f32::consts::PI);
                }
            }
            let mut car = atlas.rush(if k.drifting { 14 } else { 4 }, Vec2::splat(152.));
            car.flip_x = k.drifting && k.steer > 0.;
            let shake = k.impact * (k.impact * 36.).sin();
            draw(car, x, PLAYER_Y + 63., 7.2, -k.steer * 0.08 + shake * 0.3);
        }
    }
    for (_, _, mut visibility) in pool {
        *visibility = Visibility::Hidden;
    }
}
