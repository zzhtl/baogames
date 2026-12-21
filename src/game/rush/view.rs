use super::kart::LAPS;
use super::road::{HALF_WIDTH, LANE, PLAYER_Y, Road};
use super::runner::{Obstacle, Runner};
use super::{Course, RushStage};
use crate::common::render::{UiFont, set_text};
use crate::common::settings::{InputAction, PlayerBindings};
use crate::game::hud::hud_text;
use crate::game::model::{GameEntity, GameKind, GameSession};
use crate::game::pointer::button;
use crate::game::storybook::{CREAM, HONEY, INK, PINE, StoryArt};
use bevy::prelude::*;

#[derive(Component)]
pub(in crate::game) struct Billboard;
#[derive(Component)]
pub(in crate::game) struct StartPanel;
#[derive(Component)]
pub(in crate::game) struct RoadMesh;
#[derive(Component)]
pub(in crate::game) enum Readout {
    Progress,
    Stats,
    Hint,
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
    commands.spawn((
        art.scene(kind, Vec2::new(width, 290.)),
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
    let instructions = if runner {
        button(
            commands,
            art,
            font,
            root,
            Vec2::new(212., -237.),
            80.,
            "跳跃",
            InputAction::Primary,
        );
        button(
            commands,
            art,
            font,
            root,
            Vec2::new(301., -237.),
            80.,
            "滑行",
            InputAction::Secondary,
        );
        format!("左右换道     {primary} 跳跃     {secondary} 滑行")
    } else {
        button(
            commands,
            art,
            font,
            root,
            Vec2::new(257., -237.),
            168.,
            "加速",
            InputAction::Secondary,
        );
        format!("左右转向     按住 {primary} 漂移     {secondary} 加速")
    };
    let panel = commands
        .spawn((
            art.rounded(Vec2::new(422., 84.), HONEY),
            Transform::from_xyz(0., 165., 0.),
            ChildOf(root),
            StartPanel,
        ))
        .id();
    hud_text(
        commands,
        font,
        panel,
        &format!("{}   ·   点击或按 {primary} 出发", kind.short_title()),
        Vec2::Y * 16.,
        22.,
        INK,
        (),
    );
    hud_text(
        commands,
        font,
        panel,
        &instructions,
        Vec2::Y * -16.,
        17.,
        INK,
        (),
    );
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
    match row.lanes[lane] {
        Obstacle::Rock => {
            let left = row.lanes[..lane].contains(&Obstacle::Clear);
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
            } else if k.grass() {
                "驶回灰色赛道，恢复速度".to_string()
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
    mut panels: Single<&mut Visibility, With<StartPanel>>,
    mut labels: Query<(&Readout, &mut Text2d)>,
) {
    if !stage.is_changed() {
        return;
    }
    **panels = if stage.ready {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let [progress, stats, hint] = readouts(&stage, session.level);
    for (label, mut text) in &mut labels {
        set_text(
            &mut text,
            match label {
                Readout::Progress => &progress,
                Readout::Stats => &stats,
                Readout::Hint => &hint,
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
            let x = slice.x(side * 1.62);
            draw(
                shadow(Vec2::new(size * 0.8, size * 0.16)),
                x,
                slice.y,
                z - 0.02,
                0.,
            );
            draw(
                atlas.rush(if variant < 2 { 9 } else { 8 }, Vec2::splat(size)),
                x,
                slice.y + size * 0.45,
                z,
                0.,
            );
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

    match &stage.course {
        Course::Run(r) => {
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
                let slice = road.at(at - r.distance);
                let s = slice.scale;
                let wave = (r.distance * 0.65 + at).sin();
                draw(
                    atlas.token(4, 54. * s),
                    slice.x(lane as f32 * LANE),
                    slice.y + (37. + wave * 5.) * s,
                    5. * s + 0.03,
                    wave * 0.15,
                );
            }
            let x = r.x * LANE * HALF_WIDTH;
            let height = r.height();
            let stride = (r.distance * 1.25) as usize % 4;
            let frame = if height > 0. {
                2
            } else if r.slide > 0. {
                3
            } else {
                stride % 2
            };
            let y = PLAYER_Y + height * 114. + if r.slide > 0. { 35. } else { 62. };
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
                if r.slide > 0. {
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
            for (i, &at) in k.rivals.iter().enumerate() {
                let d = at - k.distance;
                if !(-6.0..=road.far()).contains(&d) {
                    continue;
                }
                let slice = road.at(d);
                let s = slice.scale;
                let x = slice.x(k.rival_x(i));
                let mut car = atlas.rush(5 + i, Vec2::splat(115. * s));
                car.color = Color::WHITE.with_alpha(((d + 6.) / 6.).min(1.));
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
            if k.boost > 0. || k.drifting {
                for side in [-1., 1.] {
                    let size = if k.boost > 0. { 68. } else { 34. };
                    let exhaust = x + side * if k.boost > 0. { 18. } else { 55. };
                    draw(
                        atlas.token(17, size + 7. * (k.time * 32.).sin()),
                        exhaust,
                        PLAYER_Y - 6.,
                        7.1,
                        std::f32::consts::PI,
                    );
                }
            }
            let mut car = atlas.rush(if k.drifting { 14 } else { 4 }, Vec2::splat(152.));
            car.flip_x = k.drifting && k.steer > 0.;
            draw(car, x, PLAYER_Y + 63., 7.2, -k.steer * 0.08);
        }
    }
    for (_, _, mut visibility) in pool {
        *visibility = Visibility::Hidden;
    }
}
