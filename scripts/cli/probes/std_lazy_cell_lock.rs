// since 1.80, edition 2015

use std::cell::LazyCell;
use std::sync::LazyLock;
pub static L: LazyLock<String> = LazyLock::new(|| String::new());
pub fn g() -> u8 {
    let c = LazyCell::new(|| 1u8);
    *c
}
