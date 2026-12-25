use core::ops::{Bound, RangeBounds};
use core::range::Range;

#[derive(Clone, Copy)]
pub struct Span {
    pub bytes: Range<usize>,
}

pub fn is_open_ended(range: impl RangeBounds<usize>) -> bool {
    matches!(range.end_bound(), Bound::Unbounded)
}

impl Span {
    pub fn text(self, source: &str) -> &str {
        &source[self.bytes]
    }
}
