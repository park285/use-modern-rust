use frames::{CHECKSUM_OFFSET, Frame, Header, KIND_OFFSET, LENGTH_OFFSET};

extern "C" {
    fn frame_length(frame: *const Frame) -> u32;
}

#[test]
fn offsets_and_the_exported_function_match_the_layout() {
    let header = Header { kind: 1, length: 7 };
    let frame = Frame { id: 2, header, checksum: 3 };
    let base = std::ptr::addr_of!(frame) as usize;
    assert_eq!(base + KIND_OFFSET, std::ptr::addr_of!(frame.header.kind) as usize);
    assert_eq!(base + LENGTH_OFFSET, std::ptr::addr_of!(frame.header.length) as usize);
    assert_eq!(base + CHECKSUM_OFFSET, std::ptr::addr_of!(frame.checksum) as usize);
    assert_eq!(unsafe { frame_length(&frame) }, 7);
    assert_eq!(unsafe { frame_length(std::ptr::null()) }, 0);
}
