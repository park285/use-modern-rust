pub fn sum_u32_be(bytes: &[u8]) -> (u64, &[u8]) {
    let (chunks, trailing) = bytes.as_chunks::<4>();
    let total = chunks
        .iter()
        .map(|chunk| u64::from(u32::from_be_bytes(*chunk)))
        .sum();
    (total, trailing)
}

pub fn swap_u16_pairs(bytes: &mut [u8]) -> &mut [u8] {
    let (pairs, trailing) = bytes.as_chunks_mut::<2>();
    for pair in pairs {
        pair.swap(0, 1);
    }
    trailing
}

pub fn split_trailing_words(bytes: &[u8]) -> (&[u8], &[[u8; 4]]) {
    // `as_rchunks` returns `(leading_remainder, chunks)` in reverse tuple order.
    bytes.as_rchunks::<4>()
}
