use polling::{poll_with, probe};
use std::future::{poll_fn, ready};
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Poll, Wake, Waker};

struct Counter(AtomicUsize);

impl Wake for Counter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn a_probe_polls_once_without_waiting() {
    let mut calls = 0;
    let mut future = pin!(poll_fn(|cx| {
        calls += 1;
        match calls {
            1 => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            2 => Poll::Ready(42),
            _ => panic!("polled after completion"),
        }
    }));
    assert_eq!(probe(future.as_mut()), Poll::Pending);
    assert_eq!(probe(future.as_mut()), Poll::Ready(42));
}

#[test]
fn scheduled_work_still_notifies_the_caller() {
    let counter = Arc::new(Counter(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&counter));
    let mut polled = false;
    let task = poll_fn(|cx| {
        assert!(!polled, "poll_with must return the first Pending");
        polled = true;
        cx.waker().clone().wake();
        Poll::<u8>::Pending
    });
    assert_eq!(poll_with(pin!(task), &waker), Poll::Pending);
    assert_eq!(counter.0.load(Ordering::Relaxed), 1);
    assert_eq!(poll_with(pin!(ready(8)), &waker), Poll::Ready(8));
    assert_eq!(counter.0.load(Ordering::Relaxed), 1);
}
