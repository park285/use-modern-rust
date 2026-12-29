// since 1.81, edition 2015

use std::fs;
use std::io;
use std::path::Path;

pub fn check(path: &Path) -> io::Result<bool> {
    fs::exists(path)
}
