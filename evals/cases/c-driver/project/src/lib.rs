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
