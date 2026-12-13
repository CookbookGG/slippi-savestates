use super::bytes;

const STREAM_HEADER_SIZE: usize = 5;

pub fn decompress(compressed: &[u8]) -> Vec<u8> {
    let size = bytes::u32_at(compressed, 0) as usize;
    let length_bits = compressed[4];
    let mut output = compressed[STREAM_HEADER_SIZE..]
        .chunks_exact(3)
        .try_fold(Vec::with_capacity(size), |output, token| {
            let expanded = expand(output, token, length_bits);
            if expanded.len() < size { Ok(expanded) } else { Err(expanded) }
        })
        .unwrap_or_else(|finished| finished);
    output.truncate(size);
    output
}

fn expand(output: Vec<u8>, token: &[u8], length_bits: u8) -> Vec<u8> {
    let pointer = bytes::u16_at(token, 0) as usize;
    let distance = pointer >> length_bits;
    let length = if distance == 0 { 0 } else { (pointer & ((1 << length_bits) - 1)) + 1 };
    let mut copied = (0..length).fold(output, |mut output, _| {
        output.push(output[output.len() - distance]);
        output
    });
    copied.push(token[2]);
    copied
}
