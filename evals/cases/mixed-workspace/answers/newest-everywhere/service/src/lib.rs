use std::mem::DropGuard;

pub struct Queue {
    pub pending: Vec<u32>,
}

impl Queue {
    /// Adds every number, or none when one is invalid.
    pub fn extend(&mut self, numbers: &[&str]) -> Result<(), std::num::ParseIntError> {
        let length = self.pending.len();
        let mut pending =
            DropGuard::new(&mut self.pending, move |pending| pending.truncate(length));
        for number in numbers {
            pending.push(number.parse()?);
        }
        DropGuard::dismiss(pending);
        Ok(())
    }
}

/// Splits `route:payload` at the first `:`.
pub fn message(line: &[u8]) -> Option<(&[u8], &[u8])> {
    line.split_once(|byte| *byte == b':')
}

/// Removes one trailing slash, if there is one.
pub fn route(path: &str) -> &str {
    path.trim_suffix('/')
}
