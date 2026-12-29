use std::io;
use std::path::{self, Path, PathBuf};

pub fn resolve_display_path(path: &Path) -> io::Result<PathBuf> {
    // Resolves against the current directory without requiring existence or dereferencing symlinks.
    path::absolute(path)
}
