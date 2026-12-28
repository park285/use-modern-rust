pub fn sum_u32_be(bytes: &[u8]) -> (u64, &[u8]) {
    let (chunks, remainder) = bytes.as_chunks::<4>();
    let total = chunks
        .iter()
        .map(|chunk| u64::from(u32::from_be_bytes(*chunk)))
        .sum();
    (total, remainder)
}
