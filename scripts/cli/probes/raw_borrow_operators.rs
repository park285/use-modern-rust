// since 1.82, edition 2015

#[repr(C, packed)]
pub struct P {
    pub a: u8,
    pub b: u32,
}
pub fn f(p: &P) -> *const u32 {
    &raw const p.b
}
pub fn g(p: &mut P) -> *mut u32 {
    &raw mut p.b
}
static mut Z: u8 = 0;
pub fn h() -> *mut u8 {
    &raw mut Z
}
pub unsafe fn k(p: *const P) -> *const u32 {
    unsafe { &raw const (*p).b }
}
