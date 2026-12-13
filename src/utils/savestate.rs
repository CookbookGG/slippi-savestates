use super::{bytes, slp};

pub const HUMAN: usize = 0;
pub const CPU: usize = 1;
pub const SLOTS: usize = 6;

pub const ACTION_STATE: usize = 4;
pub const FACING: usize = 8;
pub const ANIM_FRAME: usize = 12;
pub const POSITION_X: usize = 100;
pub const POSITION_Y: usize = 104;
pub const AIRBORNE: usize = 148;
pub const HALF_PERCENT: usize = 3684;
pub const JUMPS_USED: usize = 4048;

const STAGE: usize = 0x0E;
const MATCH_INIT_SIZE: usize = 312;
const START_FRAME: usize = MATCH_INIT_SIZE + 4;
const FIGHTERS: usize = MATCH_INIT_SIZE + 8 + 512;
const FIGHTER_SIZE: usize = 9016;
const INPUTS: usize = MATCH_INIT_SIZE + 54616;
const SLOT_HEADER_SIZE: usize = 8;
const INPUT_SIZE: usize = 6;
const SLOT_SIZE: usize = SLOT_HEADER_SIZE + 3600 * INPUT_SIZE;

pub fn stage(recording: &[u8]) -> u16 {
    bytes::u16_at(recording, STAGE)
}

pub fn start_index(recording: &[u8]) -> usize {
    slp::frame_index(bytes::i32_at(recording, START_FRAME))
}

pub fn fighter(recording: &[u8], index: usize) -> &[u8] {
    &recording[fighter_offset(index)..][..FIGHTER_SIZE]
}

pub fn with_inputs(recording: Vec<u8>, fighter: usize, slot: usize, inputs: &[[u8; INPUT_SIZE]]) -> Vec<u8> {
    let offset = slot_offset(fighter, slot) + SLOT_HEADER_SIZE;
    bytes::replaced(recording, offset, &inputs.concat())
}

pub fn inputs(recording: &[u8], fighter: usize, slot: usize) -> Vec<[u8; INPUT_SIZE]> {
    let start = slot_offset(fighter, slot);
    let count = bytes::u32_at(recording, start + 4) as usize;
    recording[start + SLOT_HEADER_SIZE..][..count * INPUT_SIZE]
        .chunks_exact(INPUT_SIZE)
        .map(|input| std::array::from_fn(|i| input[i]))
        .collect()
}

fn slot_offset(fighter: usize, slot: usize) -> usize {
    INPUTS + (fighter * SLOTS + slot) * SLOT_SIZE
}

fn fighter_offset(index: usize) -> usize {
    FIGHTERS + index * FIGHTER_SIZE
}
