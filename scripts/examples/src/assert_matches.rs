use std::assert_matches;

#[derive(Debug)]
pub enum Event {
    Ready(u32),
    Closed,
}

pub fn require_ready(event: &Event) {
    assert_matches!(event, Event::Ready(id) if *id > 0);
}
