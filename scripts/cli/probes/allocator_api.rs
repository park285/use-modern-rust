// since 1.100, edition 2015

use std::alloc::{AllocError, Allocator, Global, Layout};
use std::ptr::NonNull;

pub struct Forwarding;

unsafe impl Allocator for Forwarding {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { Global.deallocate(ptr, layout) }
    }
}

pub fn use_in() -> (Box<u32, Forwarding>, Vec<u32, Forwarding>, Vec<u32, Forwarding>) {
    let b = Box::new_in(1, Forwarding);
    let empty = Vec::new_in(Forwarding);
    let mut v = Vec::with_capacity_in(2, Forwarding);
    v.push(2);
    (b, empty, v)
}
