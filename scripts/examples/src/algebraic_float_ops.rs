pub fn dot_product(left: &[f32], right: &[f32]) -> f32 {
    left.iter().zip(right).fold(0.0f32, |acc, (&a, &b)| {
        acc.algebraic_add(a.algebraic_mul(b))
    })
}
