use std::ffi::c_int;

unsafe extern "C" {
    // Mark `safe` only when every legal Rust call is sound.
    pub safe fn fabs(x: f64) -> f64;
    // C `abs(INT_MIN)` overflows signed `int` (UB), so callers must uphold preconditions.
    unsafe fn abs(x: c_int) -> c_int;
}

pub fn checked_c_abs(x: c_int) -> Option<c_int> {
    if x == c_int::MIN {
        return None;
    }
    // SAFETY: `x != c_int::MIN`, so C `abs` cannot overflow signed `int`.
    Some(unsafe { abs(x) })
}
