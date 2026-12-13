use crate::utils::{gci, replay_buffer, savestate};
use std::path::Path;

pub fn print_summary(path: &Path) -> Result<(), String> {
    let file = std::fs::read(path).map_err(|e| e.to_string())?;
    let validity = gci::validate(&file).err().unwrap_or_else(|| "ok".into());
    let buffer = replay_buffer::unpack(&file)?;
    let recording = replay_buffer::recording(&buffer);
    println!(
        "{}: {} bytes, header checksum {validity}, version {:?}, characters {:?}, menu {:?}, recording {} bytes, hmn slots {:?}, cpu slots {:?}",
        path.display(),
        file.len(),
        &buffer[0..2],
        [buffer[8], buffer[10]],
        replay_buffer::menu_settings(&buffer),
        recording.len(),
        slot_lengths(&recording, savestate::HUMAN),
        slot_lengths(&recording, savestate::CPU),
    );
    Ok(())
}

fn slot_lengths(recording: &[u8], fighter: usize) -> Vec<usize> {
    (0..savestate::SLOTS)
        .map(|slot| savestate::inputs(recording, fighter, slot).len())
        .collect()
}
