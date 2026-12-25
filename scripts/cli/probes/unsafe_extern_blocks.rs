// since 1.82, edition 2015

use std::os::raw::{c_char, c_int};
unsafe extern "C" {
    pub safe fn abs(x: c_int) -> c_int;
    pub unsafe fn strlen(p: *const c_char) -> usize;
    pub safe static mine: c_int;
}
pub fn f() -> c_int {
    abs(mine)
}
