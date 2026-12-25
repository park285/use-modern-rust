// since 1.86, edition 2015

use std::collections::HashMap;
pub fn f(s: &mut [u8]) {
    let _ = s.get_disjoint_mut([0, 1]);
    let _ = s.get_disjoint_mut([0..1, 1..2]);
    let _ = s.get_disjoint_mut([0..=1, 2..=3]);
    unsafe {
        let _ = s.get_disjoint_unchecked_mut([0, 1]);
    }
}
pub fn g(m: &mut HashMap<String, u8>) {
    let _ = m.get_disjoint_mut(["a", "b"]);
    unsafe {
        let _ = m.get_disjoint_unchecked_mut(["a", "b"]);
    }
}
