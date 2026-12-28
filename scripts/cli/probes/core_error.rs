// since 1.81, edition 2015
#![no_std]
extern crate std;

#[derive(Debug)]
pub struct Failed;

impl core::fmt::Display for Failed {
    fn fmt(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
        formatter.write_str("failed")
    }
}

impl core::error::Error for Failed {}

pub fn as_std(error: &Failed) -> &dyn std::error::Error {
    error
}
