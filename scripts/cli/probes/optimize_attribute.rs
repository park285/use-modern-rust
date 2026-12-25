// since 1.101, edition 2015

#[optimize(size)]
pub fn a() {}
#[optimize(speed)]
pub fn b() {}
#[optimize(none)]
pub fn c() {}
pub struct S;
impl S {
    #[optimize(size)]
    pub fn m(&self) {}
}
impl Clone for S {
    #[optimize(size)]
    fn clone(&self) -> S {
        S
    }
}
