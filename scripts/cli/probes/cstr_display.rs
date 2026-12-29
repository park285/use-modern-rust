// since 1.101, edition 2015

use std::ffi::CStr;

pub fn format_cstr(s: &CStr) -> String {
    format!("{}", s.display())
}
