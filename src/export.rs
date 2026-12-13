use crate::job::Job;
use crate::utils::{clock, gci, inputs, replay_buffer, savestate, slp};
use slp_parser::Game;

const MENU_SETTINGS: [u8; 6] = [2, 1, 3, 1, 0, 1];

pub fn build(game: &Game, job: &Job) -> Result<Vec<u8>, String> {
    let base = build_from_replay(game, job)?;
    let buffer = replay_buffer::unpack(&base)?;
    let recording = replay_buffer::recording(&buffer);
    let exact_recording = restore_exact_inputs(game, job, recording);
    let patched_buffer = replay_buffer::with_recording(buffer, exact_recording);
    let configured_buffer = replay_buffer::with_menu_settings(patched_buffer, MENU_SETTINGS);
    pack(game, job, &configured_buffer)
}

fn build_from_replay(game: &Game, job: &Job) -> Result<Vec<u8>, String> {
    tm_replay::construct_tm_replay_from_slp(
        game,
        job.seats.human_side,
        slp::frame_index(job.start_frame),
        (job.end_frame - job.start_frame) as usize,
        &job.title,
        0,
    )
    .map_err(|e| format!("{}: {e:?}", job.slug))
}

fn restore_exact_inputs(game: &Game, job: &Job, recording: Vec<u8>) -> Vec<u8> {
    let played = slp::played_range(game, savestate::start_index(&recording), job.end_frame, job.seats);
    [
        (savestate::HUMAN, slp::frames(game, job.seats.human)),
        (savestate::CPU, slp::frames(game, job.seats.cpu)),
    ]
    .into_iter()
    .fold(recording, |recording, (fighter, frames)| {
        let exact: Vec<_> = frames[played.clone()].iter().map(inputs::recorded).collect();
        savestate::with_inputs(recording, fighter, 0, &exact)
    })
}

fn pack(game: &Game, job: &Job, buffer: &[u8]) -> Result<Vec<u8>, String> {
    let time = clock::at_frame(game.info.start_time.fields(), job.start_frame);
    tm_replay::construct_tm_replay_from_replay_buffer(time, &display_name(&job.title), buffer)
        .map(gci::with_matching_block_count)
        .map(|file| gci::with_save_id(file, &job.save_id))
        .map_err(|e| format!("{}: {e:?}", job.slug))
}

fn display_name(name: &str) -> [u8; 31] {
    std::array::from_fn(|i| name.as_bytes().get(i).copied().unwrap_or(0))
}
