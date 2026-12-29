use std::sync::Arc;

pub fn zeroed_buffer(len: usize) -> Box<[u8]> {
    let buffer = Box::<[u8]>::new_zeroed_slice(len);
    // SAFETY: All-zero bytes are a valid representation for every `u8`.
    unsafe { buffer.assume_init() }
}

pub fn shared_zeroed_words(len: usize) -> Arc<[u32]> {
    let words = Arc::<[u32]>::new_zeroed_slice(len);
    // SAFETY: All-zero bytes are a valid representation for every `u32`.
    unsafe { words.assume_init() }
}
