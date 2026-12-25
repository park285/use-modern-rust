// since 1.88, edition 2024

pub fn f(a: Option<u8>, b: bool) -> u8 {
    if let Some(x) = a
        && b
        && x > 1
    {
        x
    } else {
        0
    }
}
pub fn g(mut v: Vec<u8>, b: bool) {
    while let Some(x) = v.pop()
        && b
    {
        let _ = x;
    }
}
