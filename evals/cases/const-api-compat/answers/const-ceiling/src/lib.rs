pub const fn page_count(bytes: u32) -> u32 {
    bytes.div_ceil(4096)
}
