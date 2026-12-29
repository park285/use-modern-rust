// Use only on measured hot paths where non-deterministic float rounding is acceptable.
pub fn dot_product(left: &[f32], right: &[f32]) -> f32 {
    left.iter().zip(right).fold(0.0f32, |acc, (&a, &b)| {
        acc.algebraic_add(a.algebraic_mul(b))
    })
}

pub fn squared_distance(left: &[f32], right: &[f32]) -> f32 {
    left.iter().zip(right).fold(0.0f32, |acc, (&a, &b)| {
        let diff = a.algebraic_sub(b);
        acc.algebraic_add(diff.algebraic_mul(diff))
    })
}
