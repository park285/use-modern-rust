use std::collections::HashMap;
use std::slice::GetDisjointMutError;

pub fn add_to_pair(
    values: &mut [u32],
    left: usize,
    right: usize,
    delta: u32,
) -> Result<(), GetDisjointMutError> {
    let [a, b] = values.get_disjoint_mut([left, right])?;
    *a += delta;
    *b += delta;
    Ok(())
}

pub fn transfer(balances: &mut HashMap<&str, u32>, from: &str, to: &str, amount: u32) -> bool {
    if from == to {
        return false;
    }
    // `HashMap::get_disjoint_mut` panics on duplicate keys; guard equality above.
    let [Some(src), Some(dst)] = balances.get_disjoint_mut([from, to]) else {
        return false;
    };
    let Some(remaining) = src.checked_sub(amount) else {
        return false;
    };
    let Some(updated) = dst.checked_add(amount) else {
        return false;
    };
    *src = remaining;
    *dst = updated;
    true
}
