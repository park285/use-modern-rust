// since 1.77, edition 2015

use std::fs::File;
use std::io;
use std::path::Path;

pub fn create(path: &Path) -> io::Result<File> {
    File::create_new(path)
}
