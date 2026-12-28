#[repr(C, packed)]
pub struct PackedHeader {
    pub version: u8,
    pub length: u32,
}

pub fn read_length(header: &PackedHeader) -> u32 {
    let ptr = &raw const header.length;
    // SAFETY: `header` is a valid shared reference and `read_unaligned` handles packed alignment.
    unsafe { ptr.read_unaligned() }
}
