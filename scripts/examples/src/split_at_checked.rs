pub fn split_header(frame: &[u8], header_len: usize) -> Option<(&[u8], &[u8])> {
    frame.split_at_checked(header_len)
}

pub fn split_utf8_prefix(text: &str, byte_index: usize) -> Option<(&str, &str)> {
    // Returns `None` on out-of-bounds indices or non-UTF-8 char boundaries.
    text.split_at_checked(byte_index)
}
