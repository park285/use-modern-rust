#![no_std]

use core::mem::DropGuard;

pub struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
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
        let mut offset = DropGuard::new(&mut self.offset, move |offset| *offset = saved);
        let first = *self.bytes.get(**offset)?;
        if first == 0 {
            return None;
        }
        **offset += 1;
        let second = *self.bytes.get(**offset)?;
        if second == 0 {
            return None;
        }
        **offset += 1;
        DropGuard::dismiss(offset);
        Some((first, second))
    }
}

/// Splits `header:body` at the first `:`.
pub fn split_packet(packet: &[u8]) -> Option<(&[u8], &[u8])> {
    packet.split_once(|byte| *byte == b':')
}

/// Removes one optional preamble prefix if present.
pub fn skip_preamble<'a>(packet: &'a [u8], preamble: &[u8]) -> &'a [u8] {
    packet.trim_prefix(preamble)
}
