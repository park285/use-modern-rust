#![no_std]

pub struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

struct Rewind<'a> {
    offset: &'a mut usize,
    saved: usize,
    armed: bool,
}

impl Drop for Rewind<'_> {
    fn drop(&mut self) {
        if self.armed {
            *self.offset = self.saved;
        }
    }
}

impl<'a> Reader<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub const fn position(&self) -> usize {
        self.offset
    }

    /// Reads two non-zero tag bytes or rewinds `offset` on failure.
    pub fn read_nonzero_pair(&mut self) -> Option<(u8, u8)> {
        let saved = self.offset;
        let mut rewind = Rewind {
            offset: &mut self.offset,
            saved,
            armed: true,
        };
        let first = *self.bytes.get(*rewind.offset)?;
        if first == 0 {
            return None;
        }
        *rewind.offset += 1;
        let second = *self.bytes.get(*rewind.offset)?;
        if second == 0 {
            return None;
        }
        *rewind.offset += 1;
        rewind.armed = false;
        Some((first, second))
    }
}

/// Splits `header:body` at the first `:`.
pub fn split_packet(packet: &[u8]) -> Option<(&[u8], &[u8])> {
    let colon = packet.iter().position(|byte| *byte == b':')?;
    Some((&packet[..colon], &packet[colon + 1..]))
}

/// Removes one optional preamble prefix if present.
pub fn skip_preamble<'a>(packet: &'a [u8], preamble: &[u8]) -> &'a [u8] {
    match packet.strip_prefix(preamble) {
        Some(rest) => rest,
        None => packet,
    }
}
