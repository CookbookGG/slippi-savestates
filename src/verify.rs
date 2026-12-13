use crate::job::{Job, MIN_LEAD_FRAMES};
use crate::utils::{bytes, characters, gci, inputs, replay_buffer, savestate, slp};
use slp_parser::{Direction, Frame, Game};
use std::path::Path;

pub fn check(path: &Path, game: &Game, job: &Job) -> Result<usize, String> {
    let file = std::fs::read(path).map_err(|e| e.to_string())?;
    gci::validate(&file)?;
    let buffer = replay_buffer::unpack(&file)?;
    let recording = replay_buffer::recording(&buffer);
    let start = savestate::start_index(&recording);
    let played = slp::played_range(game, start, job.end_frame, job.seats);
    let human = slp::frames(game, job.seats.human);
    let cpu = slp::frames(game, job.seats.cpu);
    let checks = [
        ("lead", job.interaction_frame - slp::replay_frame(start) >= MIN_LEAD_FRAMES),
        ("human character", job.player.to_u8_external() == Some(buffer[8])),
        ("stage", savestate::stage(&recording) == game.info.stage.to_u16_external()),
        ("human state", matches_frame(&recording, savestate::HUMAN, &human[start])),
        ("cpu state", matches_frame(&recording, savestate::CPU, &cpu[start])),
        ("human inputs", matches_inputs(&recording, savestate::HUMAN, &human[played.clone()])),
        ("cpu inputs", matches_inputs(&recording, savestate::CPU, &cpu[played])),
        ("unused slots", unused_slots_are_empty(&recording)),
    ];
    match checks.iter().find(|(_, passed)| !passed) {
        Some((name, _)) => Err(format!("{}: {name} mismatch", job.slug)),
        None => Ok(start),
    }
}

fn matches_frame(recording: &[u8], fighter: usize, frame: &Frame) -> bool {
    let state = savestate::fighter(recording, fighter);
    let facing = match frame.direction {
        Direction::Left => -1.0,
        Direction::Right => 1.0,
    };
    bytes::u32_at(state, savestate::ACTION_STATE) == frame.state.as_u16() as u32
        && bytes::f32_at(state, savestate::FACING) == facing
        && bytes::f32_at(state, savestate::ANIM_FRAME) == frame.anim_frame
        && bytes::f32_at(state, savestate::POSITION_X) == frame.position.x
        && bytes::f32_at(state, savestate::POSITION_Y) == frame.position.y
        && bytes::f32_at(state, savestate::HALF_PERCENT) * 2.0 == frame.percent
        && (bytes::u32_at(state, savestate::AIRBORNE) == 1) == frame.is_airborne
        && characters::jump_count(frame.character) - state[savestate::JUMPS_USED] == frame.jumps_remaining
}

fn matches_inputs(recording: &[u8], fighter: usize, frames: &[Frame]) -> bool {
    let expected: Vec<[u8; 6]> = frames.iter().map(inputs::recorded).collect();
    savestate::inputs(recording, fighter, 0) == expected
}

fn unused_slots_are_empty(recording: &[u8]) -> bool {
    [savestate::HUMAN, savestate::CPU]
        .iter()
        .all(|&fighter| (1..savestate::SLOTS).all(|slot| savestate::inputs(recording, fighter, slot).is_empty()))
}
