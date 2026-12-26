use std::cmp::min;

pub fn get_suffix(bytes: &[u8], count: usize) -> &[u8] {
    &bytes[bytes.len() - min(count, bytes.len())..]
}
