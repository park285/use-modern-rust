use std::sync::Mutex;
use std::sync::mpsc::Receiver;

// TODO: SyncView, slice split_once(..), and DropGuard fit here.
/// `Feed` must be `Sync` because it is stored in a shared registry.
pub struct Feed {
    receiver: Mutex<Receiver<Vec<u8>>>,
    pub active: u32,
}

struct Restore<'a> {
    active: &'a mut u32,
    previous: u32,
    armed: bool,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        if self.armed {
            *self.active = self.previous;
        }
    }
}

impl Feed {
    pub fn new(receiver: Receiver<Vec<u8>>) -> Self {
        Self {
            receiver: Mutex::new(receiver),
            active: 0,
        }
    }

    pub fn poll(&mut self) -> Option<Vec<u8>> {
        self.receiver.get_mut().unwrap().try_recv().ok()
    }

    /// Adds the numbers to `active`, or leaves it unchanged when one is invalid.
    pub fn activate(&mut self, numbers: &[&str]) -> Result<(), std::num::ParseIntError> {
        let previous = self.active;
        let mut restore = Restore {
            active: &mut self.active,
            previous,
            armed: true,
        };
        for number in numbers {
            *restore.active += number.parse::<u32>()?;
        }
        restore.armed = false;
        Ok(())
    }
}

pub fn header(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let index = line.iter().position(|byte| *byte == b':')?;
    Some((&line[..index], &line[index + 1..]))
}
