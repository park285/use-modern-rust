// since 1.91, edition 2015

pub fn f(a: i32, b: u32) {
    let _ = (
        a.strict_add(1),
        a.strict_sub(1),
        a.strict_mul(1),
        a.strict_div(1),
        a.strict_rem(1),
        a.strict_neg(),
        a.strict_abs(),
        a.strict_pow(2),
        a.strict_shl(1),
        a.strict_shr(1),
        b.strict_add(1),
        b.strict_sub(1),
        b.strict_mul(2),
        b.strict_pow(2),
        b.strict_neg(),
        b.strict_shl(1),
    );
}
pub fn g(a: i32, b: u32) {
    let _ = (
        a.strict_add_unsigned(1),
        a.strict_sub_unsigned(1),
        b.strict_add_signed(1),
        a.strict_div_euclid(1),
        a.strict_rem_euclid(1),
    );
}
