use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

pub fn write_if_absent(path: &Path, payload: &[u8]) -> io::Result<bool> {
    match File::create_new(path) {
        Ok(mut file) => {
            file.write_all(payload)?;
            Ok(true)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}
