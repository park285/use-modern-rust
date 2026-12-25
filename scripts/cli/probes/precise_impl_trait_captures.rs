// since 1.82, edition 2015

pub fn f<'a, T: Clone, const N: usize>(x: &'a [T; N]) -> impl Sized + use<T, N> {
    let _ = x;
    1u8
}
pub fn g<'a>(x: &'a u8) -> impl Sized + use<'a> {
    x
}
pub fn h(x: &u8) -> impl Sized + use<> {
    let _ = x;
    1u8
}
pub struct S<T>(T);
impl<T> S<T> {
    pub fn f<'a>(&'a self, l: &u8) -> impl Sized + use<'a, T> {
        let _ = l;
        &self.0
    }
    pub fn g(&self) -> impl Sized + use<T> {
        1u8
    }
}
