// since 1.89, edition 2015

pub fn n<const N: usize>(a: [u8; N]) -> usize {
    let _ = a;
    N
}
pub fn f() {
    let _ = n::<_>([1, 2]);
    let a: [u8; _] = [1, 2];
    let b: [u8; 3] = [0; _];
    let _ = (a, b);
}
