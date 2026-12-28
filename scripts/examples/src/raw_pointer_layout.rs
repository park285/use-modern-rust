use core::alloc::Layout;

/// # Safety
/// `ptr` must have valid slice metadata whose byte size does not exceed `isize::MAX`.
pub unsafe fn slice_layout(ptr: *const [u32]) -> Layout {
    // SAFETY: Caller guarantees valid slice metadata and a representable byte size.
    unsafe { Layout::for_value_raw(ptr) }
}
