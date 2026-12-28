use core::mem::offset_of;

#[repr(C)]
pub struct Header {
    pub version: u8,
    pub length: u16,
}

#[repr(C)]
pub struct Packet {
    pub tag: u8,
    pub header: Header,
}

pub const LENGTH_OFFSET: usize = offset_of!(Packet, header.length);
