use slp_parser::{Game, StageInfo};

pub fn describe_unreproduced(game: &Game, index: usize) -> String {
    match &game.stage_info {
        Some(StageInfo::Fountain(heights)) => format!(
            "platform heights not stored in savestate (replay: left {:?}, right {:?})",
            latest(&heights.heights_l, index),
            latest(&heights.heights_r, index),
        ),
        Some(StageInfo::Stadium(transformations)) => format!(
            "transformation not stored in savestate (replay: {:?})",
            latest(&transformations.events, index),
        ),
        None => "replay records no platform or transformation events".into(),
    }
}

fn latest<T: Copy>(events: &[(u32, T)], index: usize) -> Option<T> {
    events
        .iter()
        .take_while(|(frame, _)| *frame as usize <= index)
        .last()
        .map(|(_, value)| *value)
}
