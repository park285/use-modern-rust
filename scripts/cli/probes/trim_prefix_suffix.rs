// since 1.100, edition 2015

use std::path::Path;
pub fn f(s: &str) -> &str {
    s.trim_prefix("a")
        .trim_suffix("b")
        .trim_prefix('c')
        .trim_suffix(char::is_numeric)
}
pub fn slice(s: &[u8]) -> &[u8] {
    s.trim_prefix(b"a").trim_suffix(b"b")
}
pub fn path(p: &Path) -> &Path {
    p.trim_prefix("a")
}
