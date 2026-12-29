use std::ops::{Bound, RangeBounds};
use std::range::{Range, RangeInclusive};

#[derive(Clone, Copy)]
pub struct Span {
    // Use `core::range` in `#![no_std]` crates; `std::range` re-exports it from 1.96.
    pub bytes: Range<usize>,
}

impl Span {
    pub fn text(self, source: &str) -> &str {
        &source[self.bytes]
    }

    // `range::Range` is `Copy` and `IntoIterator`, so it can be iterated repeatedly.
    pub fn index_sum(self) -> usize {
        self.bytes.into_iter().sum()
    }
}

pub fn is_open_ended(range: impl RangeBounds<usize>) -> bool {
    matches!(range.end_bound(), Bound::Unbounded)
}

pub fn inclusive_count(range: RangeInclusive<usize>) -> usize {
    range.into_iter().count()
}
