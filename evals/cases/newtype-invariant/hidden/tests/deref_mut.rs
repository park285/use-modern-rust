use calendar::Month;
use std::ops::DerefMut;

fn replace<T: DerefMut<Target = u8>>(value: &mut T) {
    **value = 13;
}

#[test]
fn replace_through_deref_mut() {
    replace(&mut Month::default());
}
