// since 1.94, edition 2015

pub fn f(s: &[u8]) -> usize {
    s.array_windows::<2>().filter(|w| w[0] < w[1]).count()
}
