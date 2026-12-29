// since 1.101, edition 2015

use std::ptr::NonNull;

pub fn aligned(p: *const u8, m: *mut u8, nn: NonNull<u8>) {
    let _: Option<*const u32> = p.try_cast_aligned();
    let _: Option<*mut u32> = m.try_cast_aligned();
    let _: Option<NonNull<u32>> = nn.try_cast_aligned();
}
