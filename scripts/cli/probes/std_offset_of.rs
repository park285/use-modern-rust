// since 1.77, edition 2015

pub struct I {
    pub x: u8,
}
pub struct S {
    pub a: u32,
    pub i: I,
}
pub struct U(pub u8, pub u16);
pub const O: usize = std::mem::offset_of!(S, i);
pub const P: usize = std::mem::offset_of!(U, 1);
