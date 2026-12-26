use std::cmp;

pub fn get_prefix(bytes: &[u8], count: usize) -> &[u8] {
    &bytes[..cmp::min(count, bytes.len())]
}
