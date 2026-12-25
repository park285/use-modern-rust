use std::collections::VecDeque;

use ledger::{DebitOutcome, Transport, TransportError, find_balance, submit_debit};

struct FakeTransport {
    balances: VecDeque<Result<Option<u64>, TransportError>>,
    debits: VecDeque<Result<Result<u64, ()>, TransportError>>,
    calls: Vec<(String, u64)>,
}

impl FakeTransport {
    fn new(
        balances: impl Into<VecDeque<Result<Option<u64>, TransportError>>>,
        debits: impl Into<VecDeque<Result<Result<u64, ()>, TransportError>>>,
    ) -> Self {
        Self {
            balances: balances.into(),
            debits: debits.into(),
            calls: Vec::new(),
        }
    }
}

impl Transport for FakeTransport {
    fn query_balance(&mut self, _account: &str) -> Result<Option<u64>, TransportError> {
        self.balances.pop_front().expect("unexpected query_balance")
    }

    fn send_debit(&mut self, account: &str, amount: u64) -> Result<Result<u64, ()>, TransportError> {
        self.calls.push((account.to_owned(), amount));
        self.debits.pop_front().expect("unexpected send_debit")
    }
}

#[test]
fn find_balance_distinguishes_missing_account_from_transport_failure() {
    let account = "acct-1".to_owned();
    let mut transport = FakeTransport::new(
        vec![
            Ok(Some(90)),
            Ok(None),
            Err(TransportError::ConnectFailed),
        ],
        vec![],
    );
    assert_eq!(find_balance(&mut transport, &account), Ok(Some(90)));
    assert_eq!(find_balance(&mut transport, &account), Ok(None));
    assert_eq!(
        find_balance(&mut transport, &account),
        Err(TransportError::ConnectFailed)
    );
}

#[test]
fn submit_debit_retries_connect_failure_once_but_never_retries_ambiguous_disconnect() {
    let mut retried = FakeTransport::new(
        vec![],
        vec![Err(TransportError::ConnectFailed), Ok(Ok(40))],
    );
    assert_eq!(
        submit_debit(&mut retried, "acct-1", 10),
        Ok(DebitOutcome::Applied(40))
    );
    assert_eq!(retried.calls.len(), 2);

    let mut exhausted = FakeTransport::new(
        vec![],
        vec![
            Err(TransportError::ConnectFailed),
            Err(TransportError::ConnectFailed),
        ],
    );
    assert_eq!(
        submit_debit(&mut exhausted, "acct-1", 10),
        Err(TransportError::ConnectFailed)
    );
    assert_eq!(exhausted.calls.len(), 2);

    let mut ambiguous = FakeTransport::new(
        vec![],
        vec![Err(TransportError::LostAfterSend), Ok(Ok(30))],
    );
    assert_eq!(
        submit_debit(&mut ambiguous, "acct-1", 10),
        Ok(DebitOutcome::Unknown)
    );
    assert_eq!(ambiguous.calls.len(), 1);
}
