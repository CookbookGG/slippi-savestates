pub fn word_at(data: &[u8], offset: usize) -> [u8; 4] {
    std::array::from_fn(|i| data[offset + i])
}

pub fn u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(word_at(data, offset))
}

pub fn i32_at(data: &[u8], offset: usize) -> i32 {
    i32::from_be_bytes(word_at(data, offset))
}

pub fn f32_at(data: &[u8], offset: usize) -> f32 {
    f32::from_be_bytes(word_at(data, offset))
}

pub fn u16_at(data: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([data[offset], data[offset + 1]])
}

pub fn replaced(data: Vec<u8>, offset: usize, replacement: &[u8]) -> Vec<u8> {
    let mut copy = data;
    copy[offset..offset + replacement.len()].copy_from_slice(replacement);
    copy
}
