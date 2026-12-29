// since 1.79, edition 2015

use std::io;
use std::path::{self, Path, PathBuf};

pub fn abs(path: &Path) -> io::Result<PathBuf> {
    path::absolute(path)
}
