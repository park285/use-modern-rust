use std::mem::DropGuard;
use std::num::ParseIntError;

// Use `core::mem::DropGuard` in `#![no_std]` crates.
pub fn push_all(nums: &mut Vec<u32>, strings: &[&str]) -> Result<(), ParseIntError> {
    let len = nums.len();
    // Bind to a named variable: `let _ = DropGuard::new(..)` drops immediately (error in 1.101+).
    let mut nums = DropGuard::new(nums, move |nums| nums.truncate(len));
    for s in strings {
        nums.push(s.parse()?);
    }
    DropGuard::dismiss(nums);
    Ok(())
}

pub fn build_or_cleanup(
    strings: &[&str],
    on_abort: impl FnOnce(Vec<u32>),
) -> Result<Vec<u32>, ParseIntError> {
    let mut values = DropGuard::new(Vec::with_capacity(strings.len()), on_abort);
    for s in strings {
        values.push(s.parse()?);
    }
    // `dismiss` disarms the guard and returns the owned inner value.
    Ok(DropGuard::dismiss(values))
}
