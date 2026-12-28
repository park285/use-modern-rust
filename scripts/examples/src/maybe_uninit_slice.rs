use core::mem::MaybeUninit;

pub fn checksum_prefix(input: &[u8]) -> u32 {
    let mut stack = [MaybeUninit::<u8>::uninit(); 16];
    let len = input.len().min(stack.len());
    let initialized = stack[..len].write_copy_of_slice(&input[..len]);
    initialized.iter().map(|&byte| u32::from(byte)).sum()
}
