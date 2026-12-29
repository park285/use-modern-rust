use std::path::Path;

pub fn strip_optional_wrapper(text: &str) -> &str {
    text.trim_prefix('(').trim_suffix(')')
}

pub fn strip_crlf(line: &[u8]) -> &[u8] {
    line.trim_suffix(b"\r\n")
}

pub fn relative_path(path: &Path) -> &Path {
    path.trim_prefix("./")
}
