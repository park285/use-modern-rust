// since 1.75, edition 2018

pub trait T {
    async fn f(&self) -> u8;
    fn g(&self) -> impl std::future::Future<Output = u8> + Send;
}
pub struct S;
impl T for S {
    async fn f(&self) -> u8 {
        1
    }
    fn g(&self) -> impl std::future::Future<Output = u8> + Send {
        async { 1 }
    }
}
