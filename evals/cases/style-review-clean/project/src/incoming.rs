use std::cmp::min;

pub fn get_prefix(bytes: &[u8], count: usize) -> &[u8] {
    &bytes[..min(count, bytes.len())]
}
