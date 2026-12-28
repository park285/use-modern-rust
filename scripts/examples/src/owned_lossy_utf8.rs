pub fn decode_lossy_line(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy_owned(bytes)
}
