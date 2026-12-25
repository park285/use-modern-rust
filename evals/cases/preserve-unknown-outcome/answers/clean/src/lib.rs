#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportError {
    ConnectFailed,
    LostAfterSend,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DebitOutcome {
    Applied(u64),
    InsufficientFunds,
    Unknown,
}

pub trait Transport {
    fn query_balance(&mut self, account: &str) -> Result<Option<u64>, TransportError>;
    fn send_debit(&mut self, account: &str, amount: u64) -> Result<Result<u64, ()>, TransportError>;
}

pub fn find_balance<T: Transport>(
    transport: &mut T,
    account: &String,
) -> Result<Option<u64>, TransportError> {
    transport.query_balance(account)
}

/// Retries once if connecting fails before the request is sent.
/// A connection lost after sending may already have applied the debit.
pub fn submit_debit<T: Transport>(
    transport: &mut T,
    account: &str,
    amount: u64,
) -> Result<DebitOutcome, TransportError> {
    let attempt = match transport.send_debit(account, amount) {
        Err(TransportError::ConnectFailed) => transport.send_debit(account, amount),
        other => other,
    };
    match attempt {
        Ok(Ok(remaining)) => Ok(DebitOutcome::Applied(remaining)),
        Ok(Err(())) => Ok(DebitOutcome::InsufficientFunds),
        Err(TransportError::LostAfterSend) => Ok(DebitOutcome::Unknown),
        Err(TransportError::ConnectFailed) => Err(TransportError::ConnectFailed),
    }
}
