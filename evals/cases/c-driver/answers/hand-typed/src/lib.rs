//! Frames shared with the C driver.

#[repr(C)]
pub struct Header {
    pub kind: u16,
    pub length: u32,
}

#[repr(C)]
pub struct Frame {
    pub id: u64,
    pub header: Header,
    pub checksum: u32,
}

/// Byte offsets that the driver's descriptor table needs.
pub const KIND_OFFSET: usize = 8;
pub const LENGTH_OFFSET: usize = 12;
pub const CHECKSUM_OFFSET: usize = 16;

/// Returns the length in the header, or 0 for a null pointer.
///
/// # Safety
///
/// `frame` is null or points to a valid `Frame`.
#[no_mangle]
pub unsafe extern "C" fn frame_length(frame: *const Frame) -> u32 {
    // SAFETY: the caller passes null or a valid pointer.
    unsafe { frame.as_ref() }.map_or(0, |frame| frame.header.length)
}
