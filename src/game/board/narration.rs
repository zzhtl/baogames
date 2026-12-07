//! 每课一段内嵌的普通话音频，按提示、线索、反馈三段独立播放。
use super::BoardStage;
use crate::common::audio::AudioMix;
use crate::game::model::{GameEntity, GameKind, GameSession};
use bevy::audio::{AudioSinkPlayback, AudioSource, Volume};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy)]
pub(super) enum Line {
    Prompt,
    Hint,
    Success,
}
#[derive(Component)]
pub(in crate::game) struct Narrator;

macro_rules! clips {
    ($name:literal) => {
        [
            include_bytes!(concat!("../../../assets/board_lessons/", $name, "-1.ogg")),
            include_bytes!(concat!("../../../assets/board_lessons/", $name, "-2.ogg")),
            include_bytes!(concat!("../../../assets/board_lessons/", $name, "-3.ogg")),
            include_bytes!(concat!("../../../assets/board_lessons/", $name, "-4.ogg")),
        ]
    };
}
const AUDIO: [[&[u8]; 4]; 6] = [
    clips!("xiangqi"),
    clips!("go"),
    clips!("junqi"),
    clips!("chess"),
    clips!("halma"),
    clips!("reversi"),
];

// 每行依次为任务、线索、反馈的起点和音频终点（毫秒）。
const CUES: [[[u16; 4]; 4]; 6] = [
    [
        [0, 2874, 6171, 8576],
        [0, 3129, 6468, 9051],
        [0, 4151, 8197, 11106],
        [0, 4302, 8453, 11197],
    ],
    [
        [0, 3083, 6491, 8865],
        [0, 4256, 7072, 10236],
        [0, 5165, 9153, 12120],
        [0, 4081, 7895, 10281],
    ],
    [
        [0, 3917, 6905, 9570],
        [0, 4592, 7652, 10201],
        [0, 4245, 7537, 10181],
        [0, 3733, 7733, 10363],
    ],
    [
        [0, 3896, 7002, 9597],
        [0, 4313, 7222, 10108],
        [0, 3559, 7534, 10372],
        [0, 5010, 8418, 11659],
    ],
    [
        [0, 3498, 6790, 9303],
        [0, 4093, 7211, 10257],
        [0, 5289, 9869, 13080],
        [0, 4615, 8604, 10352],
    ],
    [
        [0, 4639, 8078, 10965],
        [0, 4151, 8163, 10502],
        [0, 3965, 7687, 10177],
        [0, 4778, 8755, 11385],
    ],
];

pub(in crate::game) fn speak(
    mut commands: Commands,
    mut stage: ResMut<BoardStage>,
    session: Res<GameSession>,
    speakers: Query<(Entity, Option<&AudioSink>), With<Narrator>>,
    mut assets: ResMut<Assets<AudioSource>>,
    mix: Res<AudioMix>,
) {
    if session.paused || stage.voice.is_none() {
        for (_, sink) in &speakers {
            if let Some(sink) = sink
                && sink.is_paused() != session.paused
            {
                if session.paused {
                    sink.pause();
                } else {
                    sink.play();
                }
            }
        }
        return;
    }
    let Some(line) = stage.voice.take() else {
        return;
    };
    let Some(lesson) = &stage.lesson else {
        return;
    };
    for (e, _) in &speakers {
        commands.entity(e).try_despawn();
    }
    if mix.sfx_volume <= 0.0 {
        return;
    }
    let group = stage.kind.index() - GameKind::Xiangqi.index();
    let cue = CUES[group][lesson.number];
    let i = line as usize;
    let source = assets.add(AudioSource {
        bytes: AUDIO[group][lesson.number].into(),
    });
    commands.spawn((
        AudioPlayer(source),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(mix.sfx_volume))
            .with_start_position(Duration::from_millis(cue[i] as u64))
            .with_duration(Duration::from_millis((cue[i + 1] - cue[i]) as u64)),
        Narrator,
        GameEntity,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::{Decodable, Source};

    #[test]
    fn all_lesson_cues_decode_to_audible_speech() {
        for (game, lessons) in AUDIO.iter().enumerate() {
            for (number, &bytes) in lessons.iter().enumerate() {
                let source = AudioSource {
                    bytes: bytes.into(),
                };
                let decoder = source.decoder();
                let rate = decoder.sample_rate() as usize;
                let samples: Vec<_> = decoder.collect();
                let cues = CUES[game][number];
                for pair in cues.windows(2) {
                    let from = pair[0] as usize * rate / 1000;
                    let to = pair[1] as usize * rate / 1000;
                    assert!(to > from + rate / 2 && to <= samples.len() + rate / 20);
                    assert!(
                        samples[from..to.min(samples.len())]
                            .iter()
                            .any(|s| s.unsigned_abs() > 600)
                    );
                }
            }
        }
    }
}
