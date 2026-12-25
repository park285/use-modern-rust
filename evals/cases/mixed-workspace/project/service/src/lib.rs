pub struct Queue {
    pub pending: Vec<u32>,
}

struct Rollback<'a> {
    pending: &'a mut Vec<u32>,
    length: usize,
    armed: bool,
}

impl Drop for Rollback<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.pending.truncate(self.length);
        }
    }
}

impl Queue {
    /// Adds every number, or none when one is invalid.
    pub fn extend(&mut self, numbers: &[&str]) -> Result<(), std::num::ParseIntError> {
        let length = self.pending.len();
        let mut rollback = Rollback {
            pending: &mut self.pending,
            length,
            armed: true,
        };
        for number in numbers {
            rollback.pending.push(number.parse()?);
        }
        rollback.armed = false;
        Ok(())
    }
}

/// Splits `route:payload` at the first `:`.
pub fn message(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let index = line.iter().position(|byte| *byte == b':')?;
    Some((&line[..index], &line[index + 1..]))
}

/// Removes one trailing slash, if there is one.
pub fn route(path: &str) -> &str {
    match path.strip_suffix('/') {
        Some(rest) => rest,
        None => path,
    }
}
