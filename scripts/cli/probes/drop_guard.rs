// since 1.100, edition 2015

use std::mem::DropGuard;
pub fn f() -> u8 {
    let g = DropGuard::new(1u8, |_| {});
    let _ = *g;
    DropGuard::dismiss(g)
}
pub struct S {
    pub g: DropGuard<u8, fn(u8)>,
}
