use super::players::Seats;
use slp_parser::{Frame, Game};
use std::path::Path;

const FRAMES_BEFORE_ZERO: i32 = 123;

pub fn read(path: &Path) -> Result<Game, String> {
    slp_parser::read_game(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn frame_index(replay_frame: i32) -> usize {
    (replay_frame + FRAMES_BEFORE_ZERO) as usize
}

pub fn replay_frame(index: usize) -> i32 {
    index as i32 - FRAMES_BEFORE_ZERO
}

pub fn played_range(game: &Game, start: usize, end_frame: i32, seats: Seats) -> std::ops::Range<usize> {
    start + 1..frame_index(end_frame).min(frames(game, seats.cpu).len())
}

pub fn frames(game: &Game, port: usize) -> &[Frame] {
    game.frames[port].as_deref().expect("port has no frames")
}
