use actions::{Action, Event, parse, report, resolve};
use std::collections::HashMap;

#[test]
fn behavior_is_unchanged() {
    assert_eq!(parse("open 4"), Action::Open(4));
    assert_eq!(parse("close  5 "), Action::Close(5));
    for line in ["open 0", "close 0", "open x", "close", "openclose 1", ""] {
        assert_eq!(parse(line), Action::Ignore, "{line}");
    }
    let keys = HashMap::from([("enter".to_owned(), 0)]);
    assert_eq!(resolve(&Event::Key("enter"), &keys), Action::Open(0));
    assert_eq!(resolve(&Event::Key("tab"), &keys), Action::Ignore);
    assert_eq!(resolve(&Event::Text("0"), &keys), Action::Close(0));
    assert_eq!(resolve(&Event::Text("x"), &keys), Action::Ignore);
    assert_eq!(resolve(&Event::Tick, &keys), Action::Ignore);
    assert_eq!(report(&[1, 2]), ["sum([1, 2]) = 3", "count(2) = 2"]);
}
