// since 1.99, edition 2015

pub fn f(v: Vec<u8>) -> String {
    String::from_utf8_lossy_owned(v)
}
pub fn g(v: Vec<u8>) -> String {
    String::from_utf8(v).unwrap_or_else(|e| e.into_utf8_lossy())
}
