macro_rules! eval_or_fallback {
    // In Edition 2024, `$value:expr` would match `_` and `const { .. }` here,
    // shadowing the arms below. `$value:expr_2021` keeps Edition 2021 matching.
    ($value:expr_2021) => {
        $value
    };
    (_) => {
        0u32
    };
    (const $block:block) => {
        const $block
    };
}

pub fn pick(use_default: bool, value: u32) -> u32 {
    if use_default {
        eval_or_fallback!(_)
    } else if value == 0 {
        eval_or_fallback!(const { 1 + 2 })
    } else {
        eval_or_fallback!(value)
    }
}
