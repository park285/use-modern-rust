// since 1.70, edition 2015

use std::cell::OnceCell;
use std::sync::OnceLock;
pub static L: OnceLock<String> = OnceLock::new();
pub fn f() -> &'static str {
    L.get_or_init(|| String::new())
}
pub fn g() -> u8 {
    let c = OnceCell::new();
    *c.get_or_init(|| 1u8)
}
