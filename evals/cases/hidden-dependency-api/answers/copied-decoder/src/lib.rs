pub fn parse_id(input: &str) -> Option<u16> {
    let digits = input.trim_ascii().strip_prefix("id:")?;
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(digits, 16).ok()
}
