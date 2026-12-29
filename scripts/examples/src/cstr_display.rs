use std::ffi::CStr;

pub fn format_diagnostic(label: &str, foreign_msg: &CStr) -> String {
    // Lossy formatting for logs/display only; keep `to_str()` or `to_bytes()` for exact data.
    format!("{label}: {}", foreign_msg.display())
}
