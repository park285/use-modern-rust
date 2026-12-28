// since 1.79, edition 2015

use std::fmt::Display;

pub fn passthrough<I: Iterator<Item: Display>>(iter: I) -> impl Iterator<Item: Display> {
    iter
}
