use std::ffi::CStr;

pub const DEFAULT_LOCALE: &CStr = c"C.UTF-8";
pub const ESCAPED_PATTERN: &CStr = cr#"^\d+"#;

pub fn default_locale_bytes() -> &'static [u8] {
    DEFAULT_LOCALE.to_bytes_with_nul()
}
