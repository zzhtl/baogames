use super::RushStage;
use super::road::{HALF_WIDTH, PLAYER_Y, Road};
use super::track::{Item, Object};
use crate::common::render::{UiFont, set_text};
use crate::common::settings::{InputAction, PlayerBindings};
use crate::game::hud::hud_text;
use crate::game::model::GameEntity;
use crate::game::pointer::button;
use crate::game::storybook::collection::Light;
use crate::game::storybook::{CREAM, HONEY, INK, PINE, StoryArt};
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

impl Item {
    fn label(self) -> (usize, &'static str) {
        match self {
            Self::Pulse => (15, "冰波减速"),
            Self::Shield => (21, "护盾防撞"),
            Self::Turbo => (17, "涡轮冲刺"),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::game) fn setup_stage(
    commands: &mut Commands,
    font: &UiFont,
    art: &StoryArt,
    root: Entity,
    level: u8,
    bindings: &PlayerBindings,
    width: f32,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
) {
    let stage = RushStage::new(level);
    let title = stage.race.track.name;
    let backdrop = art
        .collection
        .coast(usize::from(stage.race.track.sunset), Vec2::new(width, 680.));
    let gifts = [Item::Pulse, Item::Shield, Item::Turbo].map(Item::label);
    commands.spawn((backdrop, Transform::from_xyz(0., 64., -9.), GameEntity));
    commands.spawn((
        Mesh2d(meshes.add(Road::new(&stage.race).mesh())),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0., 0., -5.),
        RoadMesh,
        GameEntity,
    ));
    // 复用视野中的树木、角色、投影和拾取物，避免每帧创建实体。
    for _ in 0..160 {
        commands.spawn((Sprite::default(), Visibility::Hidden, Billboard, GameEntity));
    }
    for (label, x, y, width) in [
        (Readout::Progress, -218., 241., 246.),
        (Readout::Stats, 48., 241., 266.),
        (Readout::Hint, -89., -237., 504.),
    ] {
        let panel = commands
            .spawn((
                art.rounded(Vec2::new(width, 37.), Color::srgb(0.045, 0.12, 0.23)),
                Transform::from_xyz(x, y, 0.),
                ChildOf(root),
            ))
            .id();
        hud_text(commands, font, panel, "", Vec2::ZERO, 17., CREAM, label);
    }
    let key = |action| bindings.binding(action).keyboard.label();
    let primary = key(InputAction::Primary);
    let secondary = key(InputAction::Secondary);
    let up = key(InputAction::Up);
    let instructions =
        format!("左右转向   {primary} 漂移，松开加速   {up} 跳跃或翻滚   {secondary} 道具");
    for (x, text, action) in [
        (212., "跳跃", InputAction::Up),
        (301., "道具", InputAction::Secondary),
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
        (218., Panel::Pocket, Readout::Pocket(secondary)),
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
            art.rounded(Vec2::new(602., 108.), HONEY),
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

fn readouts(stage: &RushStage) -> [String; 3] {
    let k = &stage.race;
    let (bend, fork) = k.track.profile(k.distance + 23.);
    let hint = if stage.ready {
        format!("目标{}  ·  橙色跳台展翼，青色岔路抄近道", k.target_label())
    } else if k.impact > 0. {
        "失速！注意路障和翻滚落地时机".into()
    } else if k.wings > 0. {
        if k.roll.is_some() {
            "翻滚中！保持航向，落地喷射".into()
        } else if k.wings >= 31. {
            "展翼！按跳跃翻滚，穿金环加速".into()
        } else {
            "准备着陆，来不及翻滚了！".into()
        }
    } else if k.draft >= 1. {
        "尾流蓄满！变道喷射超车".into()
    } else if k.draft > 0. {
        format!("贴近前车吸收尾流   {:.0}%", k.draft * 100.)
    } else if k.rough() {
        "驶回主路，避开橙色隔离带".into()
    } else if k.shortcut() {
        "捷径加速！贴着青色路面走".into()
    } else if fork != 0. {
        format!(
            "岔路在前！靠{}走青色捷径",
            if fork > 0. { "右" } else { "左" }
        )
    } else if k.drift >= 0.38 {
        "漂移蓄力完成，松开喷射加速！".into()
    } else if let Some(mark) = k.track.marks.iter().find(|m| {
        m.at > k.distance
            && m.at - k.distance < 44.
            && matches!(m.object, Object::Ramp | Object::Barrier)
    }) {
        if mark.object == Object::Ramp {
            "对准橙色跳台，自动展开飞翼！".into()
        } else {
            "前方路障，跳跃或绕开！".into()
        }
    } else if bend.abs() > 0.3 {
        format!(
            "向{}转弯，按住漂移再松开",
            if bend > 0. { "右" } else { "左" }
        )
    } else {
        format!(
            "目标{}   ·   距终点 {} 米",
            k.target_label(),
            (k.finish() - k.distance).ceil() as u32
        )
    };
    [
        format!("{}    第 {} / 4 名", k.track.name, k.rank()),
        format!(
            "{:.0} km/h    进度 {:.0}%",
            k.speed * 3.6,
            100. * k.distance / k.finish()
        ),
        hint,
    ]
}

pub(in crate::game) fn hud(
    stage: Res<RushStage>,
    mut panels: Query<(&Panel, &mut Visibility)>,
    mut labels: Query<(&Readout, &mut Text2d)>,
) {
    if !stage.is_changed() {
        return;
    }
    let k = &stage.race;
    let held = k.held;
    let effect = k.effect.map(|(item, time)| {
        let ability = match item {
            Item::Pulse => "对手速度减半",
            Item::Shield => "护盾保护",
            Item::Turbo => "涡轮冲刺",
        };
        format!("{ability}   {time:.1} 秒")
    });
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
    let [progress, stats, hint] = readouts(&stage);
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
    let k = &stage.race;
    let road = Road::new(k);
    if let Some(mesh) = meshes.get_mut(&road_mesh.0) {
        *mesh = road.mesh();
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
            if k.turn(road.distance + d) * side < -0.22 {
                let mut sign = atlas.mine(5, 110. * s);
                sign.flip_x = side > 0.;
                draw(sign, slice.x(side * 1.05), slice.y + 36. * s, z, 0.);
            } else if variant == 0 || variant == 3 {
                draw(
                    atlas.racer(8, 106. * s),
                    slice.x(side * 1.05),
                    slice.y + 48. * s,
                    z,
                    0.,
                );
            } else if !k.track.sunset {
                draw(
                    atlas.explorer_art(12, 190. * s),
                    slice.x(side * 1.62),
                    slice.y + 82. * s,
                    z,
                    0.,
                );
            } else if variant == 2 {
                draw(
                    atlas.explorer_art(14, 141. * s),
                    slice.x(side * 1.9),
                    slice.y + 158. * s,
                    z,
                    0.,
                );
            }
        }
    }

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
    for mark in &k.track.marks {
        if let Object::Pickup(item) = mark.object {
            pickup(mark.at, mark.x, item.label().0);
        }
    }
    for mark in &k.track.marks {
        let d = mark.at - k.distance;
        if !(0.0..road.far()).contains(&d) {
            continue;
        }
        let slice = road.at(d);
        let s = slice.scale;
        let x = slice.x(mark.x);
        match mark.object {
            Object::Ring => {
                draw(atlas.racer(7, 229. * s), x, slice.y + 155. * s, 5. * s, 0.);
            }
            Object::Barrier => {
                draw(shadow(Vec2::new(137., 26.) * s), x, slice.y, 5. * s, 0.);
                draw(
                    atlas.mine(4, 139. * s),
                    x,
                    slice.y + 41. * s,
                    5. * s + 0.01,
                    0.,
                );
            }
            _ => {}
        }
    }
    for (i, &at) in k.rivals.iter().enumerate() {
        let d = at - k.distance;
        if !(-6.0..=road.far()).contains(&d) {
            continue;
        }
        let slice = road.at(d);
        let s = slice.scale;
        let x = slice.x(k.rival_x(i));
        let mut car = atlas.racer(3 + i, 147. * s);
        if k.using(Item::Pulse) {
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
        draw(car, x, slice.y + 60. * s, 5. * s, -0.09 * k.turn(at));
    }
    let x = k.x * HALF_WIDTH;
    let y = PLAYER_Y + k.height();
    draw(shadow(Vec2::new(183., 41.)), x, PLAYER_Y, 7., 0.);
    let aqua = Color::srgb(0.08, 0.91, 1.);
    let boost = k.using(Item::Turbo) || k.boost > 0.;
    if boost || k.roll.is_some() {
        for i in 0..28 {
            let dir = Vec2::from_angle(i as f32 * 2.4);
            let t = (k.time * 1.65 + i as f32 * 0.31).fract();
            let p = dir * Vec2::new(461., 262.) * (0.48 + t * 0.73);
            let tint = if i % 3 == 0 { aqua } else { Color::WHITE };
            let ray = atlas.light(Light::Glow, Vec2::new(154. * t, 9.), tint.with_alpha(t));
            draw(ray, p.x, p.y, 6.6, p.to_angle());
        }
    }
    if let Some(progress) = k.roll
        && progress < 1.
    {
        let angle = progress * std::f32::consts::TAU;
        for offset in [0., std::f32::consts::PI] {
            let tip = angle + offset;
            draw(
                atlas.light(Light::Arc, Vec2::splat(330.), aqua),
                x,
                y + 60.,
                7.12,
                tip - 0.96,
            );
            for i in 0..9 {
                let t = i as f32 / 9.;
                let at = Vec2::from_angle(tip - 2.1 * t) * (127. + t * 18.);
                let color = if i % 2 == 0 { CREAM } else { aqua };
                let spark = atlas.light(Light::Spark, Vec2::splat(42. * (1. - t)), color);
                draw(spark, x + at.x, y + 60. + at.y, 7.3, tip);
            }
        }
    }
    if k.draft > 0. {
        let tint = if k.draft >= 1. { HONEY } else { aqua };
        for angle in [0., std::f32::consts::PI] {
            draw(
                atlas.light(Light::Arc, Vec2::splat(241.), tint.with_alpha(k.draft)),
                x,
                y + 60.,
                7.1,
                angle,
            );
        }
    }
    if k.using(Item::Shield) {
        draw(
            atlas.form(6, Vec2::splat(264.), Color::srgba(0.20, 0.95, 1., 0.46)),
            x,
            y + 52.,
            7.1,
            0.,
        );
        draw(atlas.token(21, 58.), x + 69., y + 112., 7.4, 0.);
    }
    let flying = k.wings > 0.;
    let drift = k.drift > 0. && !flying;
    let frame = if flying {
        2
    } else if drift {
        1
    } else {
        0
    };
    let mut car = atlas.racer(frame, if flying { 283. } else { 175. });
    car.flip_x = drift && k.steer > 0.;
    let shake = k.impact * (k.impact * 36.).sin();
    draw(
        car,
        x,
        y + 60.,
        7.2,
        -k.steer * if flying { 0.23 } else { 0.09 }
            + shake * 0.3
            + k.roll.unwrap_or(0.) * std::f32::consts::TAU,
    );
    if (boost || drift) && k.roll.is_none_or(|progress| progress >= 1.) {
        let size = if drift { 23. + k.drift * 15. } else { 68. };
        for side in [-1., 1.] {
            let tint = if drift && k.drift < 0.38 { HONEY } else { aqua };
            let nozzle = x + side * if drift { 61. } else { 21. };
            draw(
                atlas.light(Light::Glow, Vec2::new(75., 171.), tint),
                nozzle,
                y - 14.,
                7.22,
                -k.steer * 0.15,
            );
            for i in 0..6 {
                let t = (k.time * 3. + i as f32 * 0.17).fract();
                let spark = atlas.light(Light::Spark, Vec2::splat(23. * (1. - t)), tint);
                draw(spark, nozzle + side * t * 48., y - 63. * t, 7.4, t * 5.);
            }
            let mut jet = atlas.token(17, size + 6. * (k.time * 33.).sin());
            if let Some(rect) = &mut jet.rect {
                rect.max.y -= 35.;
            }
            draw(jet, nozzle, y + 9., 7.3, std::f32::consts::PI);
        }
    }
    for (_, _, mut visibility) in pool {
        *visibility = Visibility::Hidden;
    }
}
