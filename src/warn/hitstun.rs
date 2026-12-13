use crate::job::Job;
use crate::utils::slp;
use slp_parser::{BroadState, Frame, Game, StandardBroadState};

pub fn check(game: &Game, job: &Job, start: usize) -> Vec<String> {
    [("player", job.seats.human), ("opponent", job.seats.cpu)]
        .into_iter()
        .filter(|(_, port)| is_unsafe(&slp::frames(game, *port)[start]))
        .map(|(role, port)| describe(role, &slp::frames(game, port)[start], start))
        .collect()
}

pub fn is_unsafe(frame: &Frame) -> bool {
    matches!(
        frame.state.broad_state(),
        BroadState::Standard(StandardBroadState::Hitstun | StandardBroadState::Grab)
    )
}

fn describe(role: &str, frame: &Frame, start: usize) -> String {
    format!(
        "{role} is in {} (hitstun, knockback or grab) at start frame {}; hitstun timers and grab links are not stored, so playback may desync",
        frame.state.internal_name(),
        slp::replay_frame(start),
    )
}
