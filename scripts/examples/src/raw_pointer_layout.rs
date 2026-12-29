use std::alloc::Layout;
use std::mem;

/// # Safety
/// `ptr` must have valid slice metadata whose byte size does not exceed `isize::MAX`.
pub unsafe fn slice_layout(ptr: *const [u32]) -> Layout {
    // SAFETY: Caller guarantees valid slice metadata and a representable byte size.
    unsafe { Layout::for_value_raw(ptr) }
}

/// # Safety
/// `ptr` must have valid slice metadata whose byte size does not exceed `isize::MAX`.
pub unsafe fn slice_size_and_align(ptr: *const [u32]) -> (usize, usize) {
    // SAFETY: Caller guarantees valid slice metadata and a representable byte size.
    let size = unsafe { mem::size_of_val_raw(ptr) };
    // SAFETY: Caller guarantees valid slice metadata for the element alignment.
    let align = unsafe { mem::align_of_val_raw(ptr) };
    (size, align)
}
