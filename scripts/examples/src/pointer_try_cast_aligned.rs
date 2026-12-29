use std::mem::size_of;

pub fn read_aligned_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.len() < size_of::<u32>() {
        return None;
    }
    // `try_cast_aligned` checks alignment only; bounds are checked above.
    let ptr = bytes.as_ptr().try_cast_aligned::<u32>()?;
    // SAFETY: `bytes` has at least `size_of::<u32>()` initialized bytes,
    // `ptr` is properly aligned for `u32`, and any 4 bytes are a valid `u32`.
    Some(unsafe { *ptr })
}
