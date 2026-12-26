use bytesource::{read_byte, Source};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Stream(u8);

impl Source for Stream {
    fn poll_byte(&mut self, cx: &mut Context<'_>) -> Poll<Option<u8>> {
        self.0 += 1;
        match self.0 {
            1 => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            2 => Poll::Ready(Some(0)),
            3 => Poll::Ready(None),
            _ => panic!("extra poll"),
        }
    }
}

#[test]
fn forwards_pending_zero_and_eof() {
    let mut stream = Stream(0);
    let mut cx = Context::from_waker(Waker::noop());
    {
        let mut byte = pin!(read_byte(&mut stream));
        assert_eq!(byte.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(byte.poll(&mut cx), Poll::Ready(Some(0)));
    }
    assert_eq!(
        pin!(read_byte(&mut stream)).poll(&mut cx),
        Poll::Ready(None)
    );
}
