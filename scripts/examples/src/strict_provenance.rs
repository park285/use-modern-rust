pub fn tag_low_bit(ptr: *const u32, tagged: bool) -> *const u32 {
    ptr.map_addr(|addr| (addr & !1) | usize::from(tagged))
}

pub fn untag_low_bit(ptr: *const u32) -> (*const u32, bool) {
    let tagged = (ptr.addr() & 1) != 0;
    (ptr.map_addr(|addr| addr & !1), tagged)
}
