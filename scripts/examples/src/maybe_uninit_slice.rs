use std::mem::MaybeUninit;

struct DropInit<'a, T>(&'a mut [MaybeUninit<T>]);

impl<T> Drop for DropInit<'_, T> {
    fn drop(&mut self) {
        // SAFETY: `DropInit` wraps a fully initialized subslice and drops it once.
        unsafe { self.0.assume_init_drop() };
    }
}

pub fn checksum_prefix(input: &[u8]) -> u32 {
    let mut stack = [MaybeUninit::<u8>::uninit(); 16];
    let len = input.len().min(stack.len());
    let initialized = stack[..len].write_copy_of_slice(&input[..len]);
    initialized.iter().map(|&byte| u32::from(byte)).sum()
}

pub fn join_cloned_prefix(input: &[String]) -> String {
    let mut stack = [const { MaybeUninit::<String>::uninit() }; 4];
    let len = input.len().min(stack.len());
    let slot = &mut stack[..len];
    // Panic-safe: if any `Clone` panics, already-cloned elements are dropped automatically.
    let _ = slot.write_clone_of_slice(&input[..len]);
    let guard = DropInit(slot);

    // SAFETY: `write_clone_of_slice` initialized every element in `guard.0`.
    for item in unsafe { guard.0.assume_init_mut() } {
        item.make_ascii_uppercase();
    }
    // SAFETY: `guard.0` remains fully initialized until `guard` drops below.
    unsafe { guard.0.assume_init_ref() }.join(",")
}
