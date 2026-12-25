// since 1.96, edition 2015

use std::{assert_matches, debug_assert_matches};
pub fn f(x: Option<u8>) {
    assert_matches!(x, Some(1), "m");
    debug_assert_matches!(x, Some(_));
}
