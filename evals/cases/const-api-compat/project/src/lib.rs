pub const fn page_count(bytes: u32) -> u32 {
    (bytes + 4095) / 4096
}
