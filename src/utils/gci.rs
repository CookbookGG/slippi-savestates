use super::bytes;

const DIRECTORY_ENTRY_SIZE: usize = 0x40;
const MEMORY_BLOCK_SIZE: usize = 8192;
const BLOCK_COUNT: usize = 0x38;
const SAVE_ID: usize = 0x1E;
const HEADER_CHECKSUM: usize = 0x1E80;
const CHECKSUM_SEED: [u8; 16] = [
    0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0xFE, 0xDC, 0xBA, 0x98, 0x76, 0x54, 0x32, 0x10,
];

pub fn with_matching_block_count(file: Vec<u8>) -> Vec<u8> {
    let blocks = block_count_of(&file);
    bytes::replaced(file, BLOCK_COUNT, &blocks.to_be_bytes())
}

pub fn with_save_id(file: Vec<u8>, save_id: &str) -> Vec<u8> {
    bytes::replaced(file, SAVE_ID, save_id.as_bytes())
}

pub fn validate(file: &[u8]) -> Result<(), String> {
    let whole_blocks = (file.len() - DIRECTORY_ENTRY_SIZE) % MEMORY_BLOCK_SIZE == 0;
    let counted = bytes::u16_at(file, BLOCK_COUNT) == block_count_of(file);
    let stored = &file[HEADER_CHECKSUM..HEADER_CHECKSUM + 16];
    let checksummed = stored == checksum(&file[DIRECTORY_ENTRY_SIZE..HEADER_CHECKSUM]);
    match (whole_blocks && counted, checksummed) {
        (false, _) => Err("block count does not match file size".into()),
        (_, false) => Err("header checksum mismatch".into()),
        _ => Ok(()),
    }
}

fn block_count_of(file: &[u8]) -> u16 {
    ((file.len() - DIRECTORY_ENTRY_SIZE) / MEMORY_BLOCK_SIZE) as u16
}

fn checksum(data: &[u8]) -> [u8; 16] {
    let sums = data.iter().enumerate().fold(CHECKSUM_SEED, |mut sums, (i, &byte)| {
        sums[i % 16] = sums[i % 16].wrapping_add(byte);
        sums
    });
    (1..16).fold(sums, |mut result, i| {
        if result[i - 1] == result[i] {
            result[i] ^= 0xFF;
        }
        result
    })
}
