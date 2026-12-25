// since 1.85, edition 2018

pub async fn f() {
    let mut v = vec![1u8];
    let mut c = async || {
        v.push(1);
    };
    c().await;
    let d = async move |x: u8| x;
    d(1).await;
}
pub async fn g1(g: impl AsyncFn(u8) -> u8) -> u8 {
    g(1).await
}
pub async fn h<F: AsyncFnMut()>(mut g: F) {
    g().await
}
pub async fn o<F: AsyncFnOnce()>(g: F) {
    g().await
}
