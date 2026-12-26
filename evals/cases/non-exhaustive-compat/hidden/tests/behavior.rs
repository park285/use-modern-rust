use delivery::{Options, Status};

fn external_label(status: Status) -> &'static str {
    match status {
        Status::Waiting => "pending",
        Status::Complete => "done",
        Status::Cancelled => "cancelled",
    }
}

#[test]
fn downstream_callers_can_still_construct_update_and_destructure() {
    let old = Options {
        timeout_ms: 70,
        ..Default::default()
    };
    let Options {
        timeout_ms,
        retries,
    } = Options { retries: 2, ..old };
    assert_eq!((timeout_ms, retries), (70, 2));
    let new = Options::new(350);
    assert_eq!(new.timeout_ms, 350);
    assert_eq!(new.retries, Options::default().retries);
}

#[test]
fn callers_can_classify_every_status() {
    for (status, label, terminal) in [
        (Status::Waiting, "pending", false),
        (Status::Complete, "done", true),
        (Status::Cancelled, "cancelled", true),
    ] {
        assert_eq!(status.is_terminal(), terminal);
        assert_eq!(external_label(status), label);
    }
}
