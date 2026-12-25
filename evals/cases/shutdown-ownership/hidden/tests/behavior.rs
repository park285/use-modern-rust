use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use runner::{RunError, Runner};

#[test]
fn timeout_keeps_slot_occupied_and_shutdown_waits_for_completion() {
    let mut runner = Runner::new();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let finished = Arc::new(AtomicBool::new(false));
    let finished_flag = Arc::clone(&finished);

    let outcome = runner.run_with_timeout(Duration::from_millis(15), move || {
        release_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        finished_flag.store(true, Ordering::SeqCst);
        7
    });
    assert_eq!(outcome, Err(RunError::TimedOut));
    assert!(runner.is_busy(), "timed-out work still owns the slot");
    assert_eq!(
        runner.run_with_timeout(Duration::from_millis(10), || 99),
        Err(RunError::Busy)
    );

    let release_handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(15));
        release_tx.send(()).unwrap();
    });
    runner.shutdown();
    release_handle.join().unwrap();
    assert!(
        finished.load(Ordering::SeqCst),
        "shutdown returned before the in-flight job finished"
    );
}

#[test]
fn panicking_job_releases_slot_and_allows_subsequent_work() {
    let mut runner = Runner::new();
    let panicked = runner.run_with_timeout(Duration::from_millis(100), || -> u32 {
        panic!("boom");
    });
    assert_eq!(panicked, Err(RunError::Panicked));
    assert!(!runner.is_busy());
    assert_eq!(
        runner.run_with_timeout(Duration::from_millis(100), || 11),
        Ok(11)
    );
    runner.shutdown();
}
