use super::{bytes, lz77};

const RECORDING_OFFSET: usize = 60;
const MENU_OFFSET: usize = 64;
const MENU_SIZE: usize = 6;

pub fn unpack(gci: &[u8]) -> Result<Vec<u8>, String> {
    let mut scratch = gci.to_vec();
    let mut buffer = tm_replay::read_replay_buffer(&mut scratch).ok_or("block checksum mismatch")?;
    buffer.truncate(menu_offset(&buffer) + MENU_SIZE);
    Ok(buffer)
}

pub fn recording(buffer: &[u8]) -> Vec<u8> {
    let start = bytes::u32_at(buffer, RECORDING_OFFSET) as usize;
    lz77::decompress(&buffer[start..menu_offset(buffer)])
}

pub fn menu_settings(buffer: &[u8]) -> &[u8] {
    &buffer[menu_offset(buffer)..][..MENU_SIZE]
}

pub fn with_recording(buffer: Vec<u8>, recording: Vec<u8>) -> Vec<u8> {
    let mut updated = buffer;
    let mut padded = recording;
    tm_replay::overwrite_recsave(&mut updated, &mut padded);
    updated
}

pub fn with_menu_settings(buffer: Vec<u8>, settings: [u8; MENU_SIZE]) -> Vec<u8> {
    let offset = menu_offset(&buffer);
    bytes::replaced(buffer, offset, &settings)
}

fn menu_offset(buffer: &[u8]) -> usize {
    bytes::u32_at(buffer, MENU_OFFSET) as usize
}
