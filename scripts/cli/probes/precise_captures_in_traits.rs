// since 1.87, edition 2015

pub trait T {
    fn f<'a>(&'a self, l: &u8) -> impl Sized + use<'a, Self>;
}
pub struct S;
impl T for S {
    fn f<'a>(&'a self, l: &u8) -> impl Sized + use<'a> {
        let _ = l;
        self
    }
}
