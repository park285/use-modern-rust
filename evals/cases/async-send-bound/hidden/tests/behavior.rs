use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::thread;

use mailer::{MemoryOutbox, Outbox};

fn noop_waker() -> Waker {
    const VTABLE: RawWakerVTable =
        RawWakerVTable::new(|p| RawWaker::new(p, &VTABLE), |_| {}, |_| {}, |_| {});
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

fn block_on_send<F: Future + Send>(future: F) -> F::Output {
    let waker = noop_waker();
    let mut context = Context::from_waker(&waker);
    let mut pinned = pin!(future);
    loop {
        if let Poll::Ready(output) = pinned.as_mut().poll(&mut context) {
            return output;
        }
        thread::yield_now();
    }
}

fn send_from_worker<O: Outbox + 'static>(
    outbox: Arc<O>,
    recipient: &'static str,
    body: &'static str,
) -> Result<usize, String> {
    thread::spawn(move || block_on_send(outbox.deliver(recipient, body)))
        .join()
        .expect("worker panicked")
}

#[test]
fn generic_caller_can_send_the_returned_future_across_threads() {
    let outbox = Arc::new(MemoryOutbox::default());
    assert_eq!(send_from_worker(Arc::clone(&outbox), "ops@example.com", "ready"), Ok(1));
    assert!(send_from_worker(Arc::clone(&outbox), "", "ignored").is_err());
    assert_eq!(
        outbox.take_all(),
        vec![("ops@example.com".to_owned(), "ready".to_owned())]
    );
}
