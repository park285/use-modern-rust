pub fn key_value(line: &[u8]) -> Option<(&[u8], &[u8])> {
    line.split_once(|byte| *byte == b'=')
}
