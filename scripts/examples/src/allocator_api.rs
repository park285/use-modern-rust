use std::alloc::{AllocError, Allocator, Global, Layout};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct CountingAlloc<'a> {
    bytes: &'a AtomicUsize,
}

impl<'a> CountingAlloc<'a> {
    pub fn new(bytes: &'a AtomicUsize) -> Self {
        Self { bytes }
    }
}

// SAFETY: Delegates directly to `Global` with matching layouts; neither `Global`
// nor `AtomicUsize::fetch_add`/`fetch_sub` can unwind, and dropping `Self` does not unwind.
unsafe impl Allocator for CountingAlloc<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let ptr = Global.allocate(layout)?;
        self.bytes.fetch_add(layout.size(), Ordering::Relaxed);
        Ok(ptr)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        self.bytes.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: `ptr` was allocated by `self` (hence by `Global`) with a fitting `layout`.
        unsafe { Global.deallocate(ptr, layout) };
    }
}

pub fn collect_in<'a>(items: &[u32], alloc: CountingAlloc<'a>) -> Vec<u32, CountingAlloc<'a>> {
    let mut out = Vec::with_capacity_in(items.len(), alloc);
    out.extend_from_slice(items);
    out
}
