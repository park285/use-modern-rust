use service::{Queue, message, route};

#[test]
fn behavior_is_unchanged() {
    let mut queue = Queue { pending: vec![1] };
    assert!(queue.extend(&["2", "3"]).is_ok());
    assert!(queue.extend(&["4", "x"]).is_err());
    assert_eq!(queue.pending, [1, 2, 3]);
    assert_eq!(message(b"a:b:c"), Some((&b"a"[..], &b"b:c"[..])));
    assert_eq!(message(b"a"), None);
    assert_eq!((route("a//"), route("a")), ("a/", "a"));
}
