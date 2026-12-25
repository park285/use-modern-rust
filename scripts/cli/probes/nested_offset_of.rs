// since 1.82, edition 2015

pub struct I {
    pub x: u8,
}
pub struct S {
    pub a: u32,
    pub i: I,
}
pub const O: usize = std::mem::offset_of!(S, i.x);
