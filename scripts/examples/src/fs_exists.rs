use std::fs;
use std::io;
use std::path::Path;

pub fn config_present(path: &Path) -> io::Result<bool> {
    // Surfaces permission and I/O errors instead of collapsing them to `false`.
    fs::exists(path)
}
