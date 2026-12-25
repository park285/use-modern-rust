// since 1.99, edition 2015

use std::alloc::Layout;
pub unsafe fn f(p: *const [u8]) -> usize {
    unsafe {
        Layout::for_value_raw(p).size()
            + std::mem::size_of_val_raw(p)
            + std::mem::align_of_val_raw(p)
    }
}
