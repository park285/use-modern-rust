use std::sync::mpsc;
use std::thread;

use relay::Relay;

const fn assert_sync<T: Sync>() {}
const _: () = assert_sync::<Relay>();

#[test]
fn shared_alert_polling_and_exclusive_commands_keep_their_contracts() {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (alert_tx, alert_rx) = mpsc::channel();
    let mut relay = Relay::new(cmd_rx, alert_rx);

    alert_tx.send("disk-full".to_owned()).unwrap();
    alert_tx.send("high-temp".to_owned()).unwrap();

    let seen = thread::scope(|scope| {
        let shared: &Relay = &relay;
        let first = scope.spawn(move || shared.poll_alert());
        let second = scope.spawn(move || shared.poll_alert());
        let mut collected: Vec<String> = [first.join().unwrap(), second.join().unwrap()]
            .into_iter()
            .flatten()
            .collect();
        collected.sort();
        collected
    });
    assert_eq!(seen, ["disk-full", "high-temp"]);
    assert_eq!(relay.poll_alert(), None);

    cmd_tx.send(42).unwrap();
    drop(cmd_tx);
    assert_eq!(relay.next_command(), Some(42));
    assert_eq!(relay.next_command(), None);
}
