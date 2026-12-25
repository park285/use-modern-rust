// since 1.100, edition 2015

pub fn f() -> Result<u8, !> {
    Ok(1)
}
pub fn g() -> u8 {
    let Ok(v) = f();
    v
}
pub struct S {
    pub n: Option<!>,
}
pub trait T {
    type E;
}
impl T for S {
    type E = !;
}
pub fn h(x: std::convert::Infallible) -> ! {
    x
}
