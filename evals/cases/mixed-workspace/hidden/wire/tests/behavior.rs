#[test]
fn behavior_is_unchanged() {
    assert_eq!(wire::version(), [1, 4, 0]);
    assert_eq!(wire::field(b"a=b=c"), Some((&b"a"[..], &b"b=c"[..])));
    assert_eq!(wire::field(b"a"), None);
    assert_eq!((wire::header_name("x-x-a"), wire::header_name("a")), ("x-a", "a"));
    assert_eq!((wire::blocks(0, 4), wire::blocks(8, 4), wire::blocks(9, 4)), (0, 2, 3));
}
