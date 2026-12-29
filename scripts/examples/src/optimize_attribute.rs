#[optimize(size)]
pub fn format_error_code(code: u16) -> String {
    format!("E{code:04}")
}

#[optimize(speed)]
pub fn mix_checksum(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(0u32, |acc, &byte| acc.rotate_left(5) ^ u32::from(byte))
}
