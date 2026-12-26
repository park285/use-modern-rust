pub fn decode(input: &str) -> Option<u16> {
    let digits = input
        .strip_prefix("id:")
        .or_else(|| input.strip_prefix("ID:"))?;
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(digits, 16).ok()
}
