use bevy::prelude::*;

use crate::common::render::set_text;
use crate::game::model::{GameKind, GameSession, SaveData};

use super::super::components::{BubbleHud, BubbleMessage};
use super::super::resources::BubbleStage;

pub fn bubble_hud_update(
    session: Res<GameSession>,
    save: Res<SaveData>,
    stage: Res<BubbleStage>,
    mut hud: Query<(&BubbleHud, &mut Text2d), Without<BubbleMessage>>,
    mut msg: Query<&mut Text2d, (With<BubbleMessage>, Without<BubbleHud>)>,
) {
    if session.kind != GameKind::BubbleBobble {
        return;
    }
    for (row, mut label) in &mut hud {
        let value = match row {
            BubbleHud::Score => session.score.to_string(),
            BubbleHud::Record => save.high_scores[session.kind.index()]
                .max(session.score)
                .to_string(),
            BubbleHud::Level => format!(
                "{} {}",
                session.level,
                super::super::constants::FORMATIONS
                    [super::super::grid::level_idx(session.level) - 1]
                    .0
            ),
            BubbleHud::Left => format!("{} 颗", stage.grid.iter().flatten().flatten().count()),
            BubbleHud::Streak => format!("×{}", stage.combo_streak),
            BubbleHud::UntilDrop => format!("{} 步", stage.shots_left_for_descend.max(0)),
        };
        set_text(&mut label, &value);
    }
    // 暂停/结束由统一覆盖层显示，这里只放玩法瞬时消息
    if let Ok(mut t) = msg.single_mut() {
        let value = if stage.message_clock > 0.0 && !session.finished {
            stage.message.as_str()
        } else {
            ""
        };
        set_text(&mut t, value);
    }
}
