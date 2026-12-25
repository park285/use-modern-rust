// since 1.101, edition 2015

pub fn f(s: &[u8]) {
    let _ = s.split_once(|b| *b == 1);
    let _ = s.rsplit_once(|b| *b == 1);
}
