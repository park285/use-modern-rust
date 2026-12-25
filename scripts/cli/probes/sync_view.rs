// since 1.101, edition 2015

use std::pin::Pin;
use std::sync::SyncView;
pub struct S {
    pub r: SyncView<std::sync::mpsc::Receiver<u8>>,
}
fn s<T: Sync>() {}
pub fn f(mut x: S) {
    s::<S>();
    let _ = x.r.as_mut().try_recv();
    let _ = x.r.into_inner();
}
pub fn p<T>(x: Pin<&mut SyncView<T>>) -> Pin<&mut T> {
    x.as_pin_mut()
}
