use feed::{Feed, header};
use std::sync::mpsc;

const fn assert_sync<T: Sync>() {}
const _: () = assert_sync::<Feed>();

#[test]
fn behavior_is_unchanged() {
    let (sender, receiver) = mpsc::channel();
    let mut feed = Feed::new(receiver);
    sender.send(b"a".to_vec()).unwrap();
    assert_eq!(feed.poll(), Some(b"a".to_vec()));
    assert_eq!(feed.poll(), None);
    assert!(feed.activate(&["1", "2"]).is_ok());
    assert!(feed.activate(&["4", "x"]).is_err());
    assert_eq!(feed.active, 3);
    assert_eq!(header(b"a:b:c"), Some((&b"a"[..], &b"b:c"[..])));
    assert_eq!(header(b"a"), None);
}
