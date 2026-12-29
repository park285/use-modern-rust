#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub fn spin_hint() {
    // SAFETY: `pause` (x86_64) and `yield` (aarch64) are architectural spin-loop hints
    // that touch no memory, stack, or flags.
    unsafe {
        std::arch::asm!(
            #[cfg(target_arch = "x86_64")]
            "pause",
            #[cfg(target_arch = "aarch64")]
            "yield",
            options(nomem, nostack, preserves_flags),
        );
    }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn spin_hint() {
    std::hint::spin_loop();
}
