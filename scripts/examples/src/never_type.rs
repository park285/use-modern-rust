use std::convert::Infallible;

pub trait Parse {
    type Error;
    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

pub struct Raw(pub String);

impl Parse for Raw {
    type Error = !;

    fn parse(input: &str) -> Result<Self, !> {
        Ok(Self(input.to_owned()))
    }
}

pub fn raw(input: &str) -> Raw {
    let Ok(raw) = Raw::parse(input);
    raw
}

pub fn unwrap_infallible<T>(result: Result<T, Infallible>) -> T {
    let Ok(value) = result;
    value
}
