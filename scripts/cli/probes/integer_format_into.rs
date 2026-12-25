// since 1.98, edition 2015

extern crate core;

use core::fmt::NumBuffer;
pub fn f(a: u64, b: i32) {
    let mut n = NumBuffer::new();
    let _ = a.format_into(&mut n);
    let mut m = NumBuffer::new();
    let _ = b.format_into(&mut m);
    let mut z = NumBuffer::new();
    let _ = 1usize.format_into(&mut z);
}
pub fn wide(a: u128) {
    let mut n = NumBuffer::new();
    let _ = a.format_into(&mut n);
}
