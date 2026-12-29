pub fn key_value(line: &[u8]) -> Option<(&[u8], &[u8])> {
    line.split_once(|byte| *byte == b'=')
}

pub fn stem_and_ext(filename: &[u8]) -> Option<(&[u8], &[u8])> {
    filename.rsplit_once(|byte| *byte == b'.')
}
