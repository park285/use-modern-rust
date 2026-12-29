// Panics on overflow in release builds too; use `checked_*` for untrusted inputs.
pub fn grid_offset(row: usize, cols: usize, col: usize) -> usize {
    row.strict_mul(cols).strict_add(col)
}

pub fn remaining_capacity(limit: usize, used: usize) -> usize {
    limit.strict_sub(used)
}
