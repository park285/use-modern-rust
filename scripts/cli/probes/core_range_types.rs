// since 1.96, edition 2015

use std::ops::RangeBounds;
use std::range::{Range, RangeFrom, RangeInclusive};
#[derive(Clone, Copy)]
pub struct S {
    pub a: Range<usize>,
    pub b: RangeInclusive<usize>,
    pub c: RangeFrom<usize>,
}
pub fn f(s: S) -> usize {
    s.a.into_iter().chain(s.b).chain(s.c).take(9).sum()
}
pub fn b(r: impl RangeBounds<usize>) {
    let _ = r.start_bound();
}
pub fn g(s: S) {
    b(0..1);
    b(s.a);
    b(s.b);
    b(s.c);
}
