// since 1.83, edition 2015

macro_rules! keep_2021 {
    ($expr:expr_2021) => {
        $expr
    };
}

pub fn eval() -> u8 {
    keep_2021!(1 + 2)
}
