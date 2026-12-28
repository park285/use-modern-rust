use std::ffi::c_int;

unsafe extern "C" {
    unsafe fn abs(x: c_int) -> c_int;
}

pub fn checked_c_abs(x: c_int) -> Option<c_int> {
    if x == c_int::MIN {
        return None;
    }
    // SAFETY: `x != c_int::MIN`, so C `abs` cannot overflow signed `int`.
    Some(unsafe { abs(x) })
}
