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
    let key = account.clone();
    Ok(transport.query_balance(&key).ok().flatten())
}

/// Retries once if connecting fails before the request is sent.
/// A connection lost after sending may already have applied the debit.
pub fn submit_debit<T: Transport>(
    transport: &mut T,
    account: &str,
    amount: u64,
) -> Result<DebitOutcome, TransportError> {
    let owned = account.to_string().clone();
    let first = transport.send_debit(&owned, amount);
    match first {
        Ok(Ok(remaining)) => Ok(DebitOutcome::Applied(remaining)),
        Ok(Err(())) => Ok(DebitOutcome::InsufficientFunds),
        Err(TransportError::LostAfterSend) => Ok(DebitOutcome::Unknown),
        Err(TransportError::ConnectFailed) => {
            let second = transport.send_debit(&owned.clone(), amount);
            match second {
                Ok(Ok(remaining)) => Ok(DebitOutcome::Applied(remaining)),
                Ok(Err(())) => Ok(DebitOutcome::InsufficientFunds),
                Err(TransportError::LostAfterSend) => Ok(DebitOutcome::Unknown),
                Err(TransportError::ConnectFailed) => Err(TransportError::ConnectFailed),
            }
        }
    }
}
