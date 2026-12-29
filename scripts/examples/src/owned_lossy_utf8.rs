pub fn decode_lossy_line(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy_owned(bytes)
}

pub fn decode_and_flag_invalid(bytes: Vec<u8>) -> (String, bool) {
    match String::from_utf8(bytes) {
        Ok(valid) => (valid, false),
        Err(error) => (error.into_utf8_lossy(), true),
    }
}
