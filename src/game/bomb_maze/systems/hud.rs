use bevy::prelude::*;

use crate::common::render::set_text;
use crate::game::model::{GameKind, GameSession};

use super::super::components::*;
use super::super::resources::BMStage;

pub fn bm_hud_update(
    session: Res<GameSession>,
    stage: Option<Res<BMStage>>,
    exits: Query<(), With<BMExit>>,
    players: Query<&BMPlayer>,
    mut remote_button: Query<&mut Visibility, With<RemoteButton>>,
    mut join_button: Query<&mut Visibility, (With<JoinButton>, Without<RemoteButton>)>,
    mut hud: Query<(&BMHud, &mut Text2d)>,
) {
    if session.kind != GameKind::BombMaze {
        return;
    }
    let Some(stage) = stage else { return };
    let mission = stage.mission();
    if let Ok(mut button) = join_button.single_mut() {
        *button = if stage.two_player {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    let mut power = [None; 2];
    for player in &players {
        if player.id < power.len() {
            power[player.id] = Some((player.max_bombs, player.bomb_range));
        }
    }
    if let Ok(mut button) = remote_button.single_mut() {
        *button = if players.iter().any(|p| p.id == 0 && p.remote) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (kind, mut text) in &mut hud {
        match kind {
            BMHud::Stage => set_text(&mut text, &format!("{} · {}", stage.level, mission.name)),
            BMHud::Time => set_text(
                &mut text,
                &format!("倒计时  {:.0} 秒", stage.time_left.max(0.0)),
            ),
            BMHud::Score => set_text(&mut text, &format!("得分 {}", session.score)),
            BMHud::Enemies => {
                if mission.quota == 0 {
                    set_text(&mut text, "可绕开对手");
                } else {
                    set_text(
                        &mut text,
                        &format!(
                            "击退  {} / {}",
                            stage.defeated.min(mission.quota),
                            mission.quota
                        ),
                    );
                }
            }
            BMHud::Lamps => {
                if !stage.lamps.is_empty() && stage.lit < stage.lamps.len() {
                    set_text(
                        &mut text,
                        &format!("亮灯  {} / {} 组", stage.lit, stage.lamps.len()),
                    );
                } else {
                    set_text(
                        &mut text,
                        if exits.is_empty() {
                            "炸开门砖"
                        } else if stage.ready() {
                            "拱门已开"
                        } else {
                            "拱门已找到"
                        },
                    );
                }
            }
            BMHud::Mode(0) => set_text(
                &mut text,
                if stage.two_player {
                    "P1 · 双人"
                } else {
                    "P1 · 单人"
                },
            ),
            BMHud::Mode(_) => set_text(&mut text, "P2"),
            BMHud::P1Lives => set_text(&mut text, &format!("♥ ×{}", stage.p1_lives.max(0))),
            BMHud::P2Lives if !stage.two_player => set_text(&mut text, "待加入"),
            BMHud::P2Power if !stage.two_player => set_text(&mut text, ""),
            BMHud::P2Lives => set_text(&mut text, &format!("♥ ×{}", stage.p2_lives.max(0))),
            BMHud::P1Power => set_text(&mut text, &power_text(power[0])),
            BMHud::P2Power => set_text(&mut text, &power_text(power[1])),
            // 暂停/结束由统一覆盖层显示，这里只放玩法提示
            BMHud::Status => {
                let s = if session.finished {
                    String::new()
                } else {
                    stage.hint(!exits.is_empty())
                };
                set_text(&mut text, &s);
            }
        }
    }
}

fn power_text(power: Option<(u8, i32)>) -> String {
    power
        .map(|(bombs, range)| format!("炸弹 {bombs} · 火力 {range}"))
        .unwrap_or_else(|| "炸弹 – · 火力 –".to_string())
}

#[cfg(test)]
mod tests {
    use super::power_text;

    #[test]
    fn power_hud_reports_capacity_and_range() {
        assert_eq!(power_text(Some((3, 5))), "炸弹 3 · 火力 5");
        assert_eq!(power_text(None), "炸弹 – · 火力 –");
    }
}
