use std::ffi::c_int;
use std::panic;

// Use `"C-unwind"` only when unwinding across foreign frames is part of the ABI contract.
pub extern "C-unwind" fn run_callback(
    cb: extern "C-unwind" fn(c_int) -> c_int,
    value: c_int,
) -> c_int {
    cb(value)
}

// Without an unwinding ABI contract, keep `"C"` and catch panics before foreign frames.
pub extern "C" fn safe_c_entry(cb: extern "C-unwind" fn(c_int) -> c_int, value: c_int) -> c_int {
    panic::catch_unwind(|| cb(value)).unwrap_or(-1)
}
