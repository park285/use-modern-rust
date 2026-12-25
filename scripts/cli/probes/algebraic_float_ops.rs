// since 1.98, edition 2015

pub fn f(a: f64, b: f32) {
    let _ = (
        a.algebraic_add(1.0),
        a.algebraic_sub(1.0),
        a.algebraic_mul(1.0),
        a.algebraic_div(1.0),
        a.algebraic_rem(1.0),
        b.algebraic_add(1.0),
    );
}
