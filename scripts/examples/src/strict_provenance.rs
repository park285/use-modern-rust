use std::mem::align_of;
use std::ptr;

// Non-dereferenced sentinel with no provenance (never dereference this pointer).
pub const TOMBSTONE: *const u32 = ptr::without_provenance(align_of::<u32>());

pub fn tag_low_bit(ptr: *const u32, tagged: bool) -> *const u32 {
    ptr.map_addr(|addr| (addr & !1) | usize::from(tagged))
}

pub fn untag_low_bit(ptr: *const u32) -> (*const u32, bool) {
    let addr = ptr.addr();
    let tagged = (addr & 1) != 0;
    (ptr.with_addr(addr & !1), tagged)
}
