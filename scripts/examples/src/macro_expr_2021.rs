macro_rules! value_or_zero {
    (_) => {
        0u32
    };
    ($value:expr_2021) => {
        $value
    };
}

pub fn pick(use_default: bool, value: u32) -> u32 {
    if use_default {
        value_or_zero!(_)
    } else {
        value_or_zero!(value)
    }
}
