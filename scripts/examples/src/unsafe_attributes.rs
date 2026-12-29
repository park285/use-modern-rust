// SAFETY: `umr_example_abi_version` is unique across the linked binary and matches the C ABI.
#[unsafe(export_name = "umr_example_abi_version")]
pub extern "C" fn abi_version() -> u32 {
    1
}

// SAFETY: `umr_example_init_flags` is unique across the linked binary and matches the C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn umr_example_init_flags() -> u32 {
    0
}
