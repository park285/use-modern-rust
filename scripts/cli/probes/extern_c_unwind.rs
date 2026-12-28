// since 1.71, edition 2015

pub type UnwindingCallback = extern "C-unwind" fn(i32) -> i32;

pub extern "C-unwind" fn callback(x: i32) -> i32 {
    x
}

pub extern "system-unwind" fn system_callback(x: i32) -> i32 {
    x
}
