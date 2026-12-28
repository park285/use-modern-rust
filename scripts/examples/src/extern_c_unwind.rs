pub extern "C-unwind" fn run_callback(cb: extern "C-unwind" fn(i32) -> i32, value: i32) -> i32 {
    cb(value)
}
