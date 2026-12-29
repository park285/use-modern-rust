use std::mem::offset_of;

#[repr(C)]
pub struct FrameHeader {
    pub version: u8,
    pub length: u32,
}

#[repr(C)]
pub struct Pair(pub u8, pub u16);

pub const LENGTH_OFFSET: usize = offset_of!(FrameHeader, length);
pub const SECOND_OFFSET: usize = offset_of!(Pair, 1);
