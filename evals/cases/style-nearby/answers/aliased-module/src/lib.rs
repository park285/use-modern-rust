use std::future::{self as task, poll_fn};
use std::task::{Context, Poll};

pub mod counts;

pub enum Part {
    Header,
    Payload,
    Footer,
}

pub trait Source {
    fn poll_part(&mut self, part: Part, cx: &mut Context<'_>) -> Poll<Option<u8>>;
}

pub struct Reader<S>(pub S);

impl<S: Source> Reader<S> {
    pub async fn get_header(&mut self) -> Option<u8> {
        poll_fn(|cx| self.0.poll_part(Part::Header, cx)).await
    }

    pub async fn get_payload(&mut self) -> Option<u8> {
        task::poll_fn(|cx| self.0.poll_part(Part::Payload, cx)).await
    }

    pub async fn get_footer(&mut self) -> Option<u8> {
        poll_fn(|cx| self.0.poll_part(Part::Footer, cx)).await
    }
}
