use frames::{Part, Reader, Source};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Frame {
    pending: bool,
    payload: Option<u8>,
}

impl Source for Frame {
    fn poll_part(&mut self, part: Part, cx: &mut Context<'_>) -> Poll<Option<u8>> {
        match part {
            Part::Header => Poll::Ready(Some(1)),
            Part::Payload if std::mem::take(&mut self.pending) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Part::Payload => Poll::Ready(self.payload.take()),
            Part::Footer => Poll::Ready(None),
        }
    }
}

#[test]
fn all_accessors_select_their_own_part() {
    let mut reader = Reader(Frame {
        pending: true,
        payload: Some(42),
    });
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(
        pin!(reader.get_header()).poll(&mut cx),
        Poll::Ready(Some(1))
    );
    {
        let mut payload = pin!(reader.get_payload());
        assert_eq!(payload.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(payload.poll(&mut cx), Poll::Ready(Some(42)));
    }
    assert_eq!(pin!(reader.get_payload()).poll(&mut cx), Poll::Ready(None));
    assert_eq!(pin!(reader.get_footer()).poll(&mut cx), Poll::Ready(None));
}
