use std::path::Path;

pub fn strip_optional_wrapper(text: &str) -> &str {
    text.trim_prefix('(').trim_suffix(')')
}

pub fn relative_path(path: &Path) -> &Path {
    path.trim_prefix("./")
}
