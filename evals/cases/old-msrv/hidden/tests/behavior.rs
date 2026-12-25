use settings::{cached_port, is_small, name, port};

#[test]
fn behavior_is_unchanged() {
    assert_eq!(port("port = 80"), Some(80));
    assert_eq!(port("port=0"), None);
    assert_eq!(port("host=80"), None);
    assert_eq!(cached_port("port=81"), Some(81));
    assert_eq!(cached_port("port=81"), Some(81));
    assert_eq!(cached_port("x"), None);
    assert_eq!((name("name:a"), name("a")), ("a", "a"));
    assert_eq!((is_small(None), is_small(Some(9)), is_small(Some(10))), (true, true, false));
}
