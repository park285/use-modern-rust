// Works in `#![no_std]` without a `std` feature; `std::error::Error` re-exports `core::error::Error`.
use core::error::Error;
use core::fmt;

#[derive(Debug, Eq, PartialEq)]
pub struct EmptyInput;

impl fmt::Display for EmptyInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("input must not be empty")
    }
}

impl Error for EmptyInput {}

pub fn non_empty(text: &str) -> Result<&str, EmptyInput> {
    if text.is_empty() {
        Err(EmptyInput)
    } else {
        Ok(text)
    }
}
