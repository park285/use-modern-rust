// since 1.86, edition 2015

pub trait A {}
pub trait B: A {}
pub fn f(b: &dyn B) -> &dyn A {
    b
}
pub fn m(b: &mut dyn B) -> &mut dyn A {
    b
}
pub fn g(b: Box<dyn B>) -> Box<dyn A> {
    b
}
pub fn h(b: std::sync::Arc<dyn B + Send + Sync>) -> std::sync::Arc<dyn A + Send + Sync> {
    b
}
pub fn r(b: *const dyn B) -> *const dyn A {
    b
}
