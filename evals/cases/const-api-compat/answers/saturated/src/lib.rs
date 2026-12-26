pub const fn page_count(bytes: u32) -> u32 {
    bytes.saturating_add(4095) / 4096
}
